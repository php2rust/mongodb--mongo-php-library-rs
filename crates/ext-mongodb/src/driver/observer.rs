//! What a [`Manager`] learns from the Rust driver's events: the command
//! events for its subscribers, the server that ran a session's command,
//! and the known servers.
//!
//! [`Manager`]: super::Manager
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the Rust driver's event handlers and the copies of one manager share the state"
)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use mongodb::bson::{self, Bson};
use mongodb::event::EventHandler;
use mongodb::event::command::CommandEvent;
use mongodb::event::sdam::SdamEvent;
use mongodb::options::{ClientOptions, ServerAddress};
use mongodb::{ServerType, TopologyType};
use php2rs_compatibility_tools::value::Thrown;

use super::monitoring::{Subscriber, Subscribers, all_subscribers, dispatch};
use crate::exception;

/// A server of the topology.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownServer {
    pub address: String,
    pub server_type: ServerType,
}

#[derive(Debug, Default)]
struct State {
    /// Whether a subscriber waits for events.
    enabled: AtomicBool,
    events: Mutex<Vec<CommandEvent>>,
    subscribers: Mutex<Subscribers>,
    /// The server of the last command.
    last_address: Mutex<Option<String>>,
    /// The sessions (the bytes of their `lsid`) whose server is asked
    /// for, and that server.
    session_addresses: Mutex<HashMap<Vec<u8>, Option<String>>>,
    servers: Mutex<Vec<KnownServer>>,
}

/// The state that the event handlers fill.
#[derive(Debug, Clone, Default)]
pub struct Observer(Arc<State>);

/// `host:port` of a server.
pub fn address_name(address: &ServerAddress) -> String {
    match address {
        ServerAddress::Tcp { host, port } => format!("{host}:{}", port.unwrap_or(27017)),
        _ => address.to_string(),
    }
}

/// The bytes of a session id document (`{id: <UUID>}`).
fn session_key(lsid: &bson::Document) -> Option<Vec<u8>> {
    match lsid.get("id") {
        Some(Bson::Binary(id)) => Some(id.bytes.clone()),
        _ => None,
    }
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, Thrown> {
    mutex
        .lock()
        .map_err(|_| exception::runtime("The manager is unusable after a panic"))
}

impl Observer {
    /// Whether both observe the same client.
    pub fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Sets the event handlers of a client.
    pub fn install(&self, options: &mut ClientOptions) {
        let observer = self.clone();
        options.command_event_handler =
            Some(EventHandler::callback(move |event| observer.command(event)));
        let observer = self.clone();
        options.sdam_event_handler =
            Some(EventHandler::callback(move |event| observer.sdam(&event)));
    }

    fn command(&self, event: CommandEvent) {
        if let CommandEvent::Started(started) = &event {
            let address = address_name(&started.connection.address);
            if let Some(key) = started
                .command
                .get_document("lsid")
                .ok()
                .and_then(session_key)
                && let Ok(mut sessions) = self.0.session_addresses.lock()
                && let Some(entry) = sessions.get_mut(&key)
            {
                *entry = Some(address.clone());
            }
            if let Ok(mut last) = self.0.last_address.lock() {
                *last = Some(address);
            }
        }
        if self.0.enabled.load(Ordering::Acquire)
            && let Ok(mut events) = self.0.events.lock()
        {
            events.push(event);
        }
    }

    fn sdam(&self, event: &SdamEvent) {
        if let SdamEvent::TopologyDescriptionChanged(changed) = event
            && let Ok(mut servers) = self.0.servers.lock()
        {
            let description = &changed.new_description;
            *servers = description
                .servers()
                .into_iter()
                .filter(|(_, info)| {
                    description.topology_type() == TopologyType::LoadBalanced
                        || info.server_type() != ServerType::Unknown
                })
                .map(|(address, info)| KnownServer {
                    address: address_name(address),
                    server_type: info.server_type(),
                })
                .collect();
            servers.sort_by(|a, b| a.address.cmp(&b.address));
        }
    }

    /// The servers that answered.
    pub fn servers(&self) -> Result<Vec<KnownServer>, Thrown> {
        lock(&self.0.servers).map(|servers| servers.clone())
    }

    /// The server of the last command.
    pub fn last_address(&self) -> Result<Option<String>, Thrown> {
        lock(&self.0.last_address).map(|address| address.clone())
    }

    /// Asks for the server that runs the next command of the session
    /// `lsid`.
    pub fn watch_session(&self, lsid: &bson::Document) -> Result<(), Thrown> {
        if let Some(key) = session_key(lsid) {
            lock(&self.0.session_addresses)?.insert(key, None);
        }
        Ok(())
    }

    /// The server that ran the last command of the session `lsid`, which
    /// [`watch_session()`](Self::watch_session) named.
    pub fn session_address(&self, lsid: &bson::Document) -> Result<Option<String>, Thrown> {
        let Some(key) = session_key(lsid) else {
            return Ok(None);
        };
        lock(&self.0.session_addresses).map(|mut sessions| sessions.remove(&key).flatten())
    }

    /// `Manager::addSubscriber($subscriber)`.
    pub fn add_subscriber(&self, subscriber: Subscriber) -> Result<(), Thrown> {
        lock(&self.0.subscribers)?.add(subscriber);
        Ok(())
    }

    /// `Manager::removeSubscriber($subscriber)`.
    pub fn remove_subscriber(&self, subscriber: &Subscriber) -> Result<(), Thrown> {
        lock(&self.0.subscribers)?.remove(subscriber);
        Ok(())
    }

    /// Runs `operation`, then calls the subscribers for its events. An
    /// exception of a subscriber replaces the operation's result.
    pub fn observe<T>(&self, operation: impl FnOnce() -> Result<T, Thrown>) -> Result<T, Thrown> {
        let subscribers = all_subscribers(&*lock(&self.0.subscribers)?);
        if subscribers.is_empty() {
            return operation();
        }
        self.0.enabled.store(true, Ordering::Release);
        let result = operation();
        self.0.enabled.store(false, Ordering::Release);
        let events = std::mem::take(&mut *lock(&self.0.events)?);
        dispatch(events, &subscribers)?;
        result
    }
}
