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

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::mem;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use mongodb::bson::{self, Bson};
use mongodb::error::{Error, ErrorKind};
use mongodb::event::EventHandler;
use mongodb::event::command::CommandEvent;
use mongodb::event::sdam::SdamEvent;
use mongodb::options::{ClientOptions, ServerAddress, WriteConcern};
use mongodb::sync::ClientSession;
use mongodb::{ServerInfo, ServerType, TopologyType};
use php2rs_compatibility_tools::value::Thrown;

use super::error::{from_driver_error, is_network_error};
use super::monitoring::{Replies, Subscriber, Subscribers, all_subscribers, dispatch};
use crate::exception;

/// The number of the next operation.
static NEXT_OPERATION: AtomicI64 = AtomicI64::new(1);

thread_local! {
    /// The number of the operation that runs more than one command.
    static OPERATION: Cell<Option<i64>> = const { Cell::new(None) };
}

/// The number of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation(i64);

impl Operation {
    /// What libmongoc gives where it keeps no number.
    pub const NONE: Self = Self(0);

    /// A new operation.
    pub fn next() -> Self {
        Self(NEXT_OPERATION.fetch_add(1, Ordering::Relaxed))
    }

    /// Runs `f`, whose commands are of this operation.
    pub fn run<T>(self, f: impl FnOnce() -> T) -> T {
        let outer = OPERATION.replace(Some(self.0));
        let result = f();
        OPERATION.set(outer);
        result
    }
}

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
    /// Whether each read preference selects the same server: the client
    /// uses one server directly, or the replica set has only a primary.
    single: AtomicBool,
    /// The number of the last transaction of each session. The Rust driver
    /// counts too, but does not tell.
    transaction_numbers: Mutex<HashMap<Vec<u8>, i64>>,
    /// The sessions with a network error. The Rust driver marks them too,
    /// but does not tell.
    dirty_sessions: Mutex<HashSet<Vec<u8>>>,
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
            let mut all = description.servers().into_values();
            let is_primary = |info: ServerInfo<'_>| info.server_type() == ServerType::RsPrimary;
            let single = description.topology_type() == TopologyType::Single
                || all.next().is_some_and(is_primary) && all.next().is_none();
            self.0.single.store(single, Ordering::Release);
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

    /// Whether each read preference selects the same server.
    pub fn is_single(&self) -> bool {
        self.0.single.load(Ordering::Acquire)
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

    /// Marks `session` as dirty if `error`, of its command, is a network
    /// error.
    pub fn note_error(&self, session: &ClientSession, error: &Error) {
        if is_network_error(error)
            && let Some(key) = session_key(session.id())
            && let Ok(mut dirty) = self.0.dirty_sessions.lock()
        {
            dirty.insert(key);
        }
    }

    /// Whether a command of `session` had a network error.
    pub fn is_dirty(&self, session: &ClientSession) -> bool {
        session_key(session.id()).is_some_and(|key| {
            let dirty = self.0.dirty_sessions.lock();
            dirty.is_ok_and(|dirty| dirty.contains(&key))
        })
    }

    /// Counts a transaction that `session` started.
    pub fn count_transaction(&self, session: &ClientSession) -> Result<i64, Thrown> {
        let key = session_key(session.id()).unwrap_or_default();
        let mut numbers = lock(&self.0.transaction_numbers)?;
        let number = numbers.entry(key).or_default();
        *number += 1;
        let number = *number;
        drop(numbers);
        Ok(number)
    }

    /// The transaction number for a write that can run twice, or `None` if
    /// the servers do not support it (a server that is not in a replica
    /// set).
    ///
    /// The numbers of a session must increase, and the Rust driver keeps
    /// its counter to itself. A transaction that starts and ends without a
    /// command increases the counter and sends nothing.
    pub fn next_transaction_number(
        &self,
        session: &mut ClientSession,
    ) -> Result<Option<i64>, Thrown> {
        let acknowledged = WriteConcern::nodes(1);
        match session
            .start_transaction()
            .write_concern(acknowledged)
            .run()
        {
            Ok(()) => {}
            Err(error) if matches!(&*error.kind, ErrorKind::Transaction { .. }) => return Ok(None),
            Err(error) => return Err(from_driver_error(&error)),
        }
        session
            .abort_transaction()
            .run()
            .map_err(|error| from_driver_error(&error))?;
        self.count_transaction(session).map(Some)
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
    ///
    /// An operation of several commands calls [`Delivery::now()`] between
    /// them.
    pub fn observe<T>(
        &self,
        operation: impl FnOnce(&Delivery<'_>) -> Result<T, Thrown>,
    ) -> Result<T, Thrown> {
        let subscribers = all_subscribers(&*lock(&self.0.subscribers)?);
        let delivery = Delivery {
            observer: self,
            operation: OPERATION.get().unwrap_or_else(|| Operation::next().0),
            subscribers: &subscribers,
            replies: Cell::new(Replies::Used),
            thrown: RefCell::new(None),
        };
        if subscribers.is_empty() {
            return operation(&delivery);
        }
        self.0.enabled.store(true, Ordering::Release);
        let result = operation(&delivery);
        delivery.now();
        self.0.enabled.store(false, Ordering::Release);
        delivery
            .thrown
            .into_inner()
            .map_or(result, |thrown| Err(thrown))
    }
}

/// Gives the events of a running operation to the subscribers.
pub struct Delivery<'a> {
    observer: &'a Observer,
    operation: i64,
    subscribers: &'a Subscribers,
    replies: Cell<Replies>,
    /// The exception of a subscriber, which ends the calls.
    thrown: RefCell<Option<Thrown>>,
}

impl Delivery<'_> {
    /// Shows the commands of this operation as libmongoc sends commands
    /// that the server does not acknowledge.
    pub fn ignore_replies(&self) {
        self.replies.set(Replies::Ignored);
    }

    /// Calls the subscribers for the events until now. They can run other
    /// commands, whose events do not belong to this operation.
    pub fn now(&self) {
        if self.subscribers.is_empty() || self.thrown.borrow().is_some() {
            return;
        }
        let state = &self.observer.0;
        state.enabled.store(false, Ordering::Release);
        let delivered = lock(&state.events)
            .map(|mut events| mem::take(&mut *events))
            .and_then(|events| {
                dispatch(events, self.operation, self.replies.get(), self.subscribers)
            });
        state.enabled.store(true, Ordering::Release);
        if let Err(thrown) = delivered {
            self.thrown.replace(Some(thrown));
        }
    }
}
