//! `MongoDB\Driver\Monitoring`: the command events of a `Manager` and the
//! subscribers that receive them.
//!
//! The Rust driver reports its events on its own threads. A [`Manager`]
//! keeps them and calls the subscribers on the caller's thread when the
//! operation ends, in the order of the events. The global subscribers
//! (`MongoDB\Driver\Monitoring\addSubscriber()`) belong to the thread, as
//! a PHP request has one thread.
//!
//! [`Manager`]: super::Manager
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "a subscriber is one PHP object: its caller keeps it, and the managers and the thread's registry share it"
)]

use std::cell::RefCell;
use std::fmt;
use std::sync::Arc;

use mongodb::bson;
use mongodb::event::command::{
    CommandEvent, CommandFailedEvent as DriverFailed, CommandStartedEvent as DriverStarted,
    CommandSucceededEvent as DriverSucceeded, ConnectionInfo,
};
use php2rs_compatibility_tools::value::{Thrown, Value};

use super::error::from_driver_error;
use crate::bson::{ObjectId, TypeMap, to_php};

/// `MongoDB\Driver\Monitoring\CommandSubscriber`. The methods do nothing
/// unless a subscriber has its own.
pub trait CommandSubscriber: Send + Sync {
    /// `commandStarted($event)`.
    fn command_started(&self, _event: &CommandStartedEvent) -> Result<(), Thrown> {
        Ok(())
    }

    /// `commandSucceeded($event)`.
    fn command_succeeded(&self, _event: &CommandSucceededEvent) -> Result<(), Thrown> {
        Ok(())
    }

    /// `commandFailed($event)`.
    fn command_failed(&self, _event: &CommandFailedEvent) -> Result<(), Thrown> {
        Ok(())
    }
}

/// A shared subscriber.
pub type Subscriber = Arc<dyn CommandSubscriber>;

/// `MongoDB\Driver\Monitoring\CommandStartedEvent`.
#[derive(Debug, Clone)]
pub struct CommandStartedEvent(DriverStarted);

/// `MongoDB\Driver\Monitoring\CommandSucceededEvent`.
#[derive(Debug, Clone)]
pub struct CommandSucceededEvent {
    event: DriverSucceeded,
    database: String,
}

/// `MongoDB\Driver\Monitoring\CommandFailedEvent`.
#[derive(Debug, Clone)]
pub struct CommandFailedEvent {
    event: DriverFailed,
    database: String,
}

/// The host and the port of an address.
pub fn host_and_port(address: &str) -> (&str, i64) {
    address
        .rsplit_once(':')
        .and_then(|(host, port)| Some((host, port.parse().ok()?)))
        .unwrap_or((address, 27017))
}

/// The accessors that the three events have.
macro_rules! common_accessors {
    ($type:ty, | $this:ident | $event:expr, $database:expr) => {
        impl $type {
            fn connection(&self) -> &ConnectionInfo {
                let $this = self;
                &$event.connection
            }

            /// `getCommandName()`.
            pub fn command_name(&self) -> &str {
                let $this = self;
                &$event.command_name
            }

            /// `getDatabaseName()`.
            pub fn database_name(&self) -> &str {
                let $this = self;
                &$database
            }

            /// `getRequestId()`.
            pub fn request_id(&self) -> String {
                let $this = self;
                $event.request_id.to_string()
            }

            /// `getOperationId()`: the Rust driver has no operation
            /// numbers, so this is the number of the request.
            pub fn operation_id(&self) -> String {
                self.request_id()
            }

            /// `getHost()`.
            pub fn host(&self) -> String {
                host_and_port(&self.connection().address.to_string())
                    .0
                    .to_owned()
            }

            /// `getPort()`.
            pub fn port(&self) -> i64 {
                host_and_port(&self.connection().address.to_string()).1
            }

            /// `getServerConnectionId()`.
            pub fn server_connection_id(&self) -> Option<i64> {
                self.connection().server_id
            }

            /// `getServiceId()`: set behind a load balancer.
            pub fn service_id(&self) -> Option<ObjectId> {
                let $this = self;
                $event.service_id.map(ObjectId::from_oid)
            }
        }
    };
}

common_accessors!(CommandStartedEvent, |this| this.0, this.0.db);
common_accessors!(CommandSucceededEvent, |this| this.event, this.database);
common_accessors!(CommandFailedEvent, |this| this.event, this.database);

impl CommandStartedEvent {
    /// `getCommand()`: the command document.
    pub fn command(&self) -> Result<Value, Thrown> {
        to_php(&self.0.command, &TypeMap::default())
    }
}

impl CommandSucceededEvent {
    /// `getReply()`: the server's reply.
    pub fn reply(&self) -> Result<Value, Thrown> {
        to_php(&self.event.reply, &TypeMap::default())
    }

    /// `getDurationMicros()`.
    pub fn duration_micros(&self) -> i64 {
        i64::try_from(self.event.duration.as_micros()).unwrap_or(i64::MAX)
    }
}

impl CommandFailedEvent {
    /// `getError()`: the exception of the command.
    pub fn error(&self) -> Thrown {
        from_driver_error(&self.event.failure)
    }

    /// `getReply()`: the server's reply, empty without one.
    pub fn reply(&self) -> Result<Value, Thrown> {
        let reply = self
            .event
            .failure
            .server_response()
            .and_then(|reply| bson::Document::try_from(reply.clone()).ok())
            .unwrap_or_default();
        to_php(&reply, &TypeMap::default())
    }

    /// `getDurationMicros()`.
    pub fn duration_micros(&self) -> i64 {
        i64::try_from(self.event.duration.as_micros()).unwrap_or(i64::MAX)
    }
}

/// The subscribers of a manager or a thread. A subscriber is in a list
/// once.
#[derive(Default, Clone)]
pub struct Subscribers(Vec<Subscriber>);

impl fmt::Debug for Subscribers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Subscribers({})", self.0.len())
    }
}

impl Subscribers {
    /// Adds a subscriber.
    pub fn add(&mut self, subscriber: Subscriber) {
        if !self.0.iter().any(|known| Arc::ptr_eq(known, &subscriber)) {
            self.0.push(subscriber);
        }
    }

    /// Removes a subscriber.
    pub fn remove(&mut self, subscriber: &Subscriber) {
        self.0.retain(|known| !Arc::ptr_eq(known, subscriber));
    }

    /// Whether there is no subscriber.
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

thread_local! {
    static GLOBAL: RefCell<Subscribers> = RefCell::default();
}

/// `MongoDB\Driver\Monitoring\addSubscriber($subscriber)`: the subscriber
/// receives the events of each manager that this thread uses.
pub fn add_subscriber(subscriber: Subscriber) {
    GLOBAL.with_borrow_mut(|global| global.add(subscriber));
}

/// `MongoDB\Driver\Monitoring\removeSubscriber($subscriber)`.
pub fn remove_subscriber(subscriber: &Subscriber) {
    GLOBAL.with_borrow_mut(|global| global.remove(subscriber));
}

/// The thread's subscribers and those of a manager.
pub fn all_subscribers(own: &Subscribers) -> Subscribers {
    let mut all = own.clone();
    GLOBAL.with_borrow(|global| {
        for subscriber in &global.0 {
            all.add(Arc::clone(subscriber));
        }
    });
    all
}

/// Calls `subscribers` for `events`; the first exception ends the calls.
pub fn dispatch(events: Vec<CommandEvent>, subscribers: &Subscribers) -> Result<(), Thrown> {
    // The Rust driver gives the database only when a command starts.
    let mut databases: Vec<(i32, String)> = Vec::new();
    let database = |databases: &[(i32, String)], id: i32| {
        databases
            .iter()
            .find(|(request, _)| *request == id)
            .map_or_default(|(_, database)| database.clone())
    };
    for event in events {
        match event {
            CommandEvent::Started(event) => {
                databases.push((event.request_id, event.db.clone()));
                let event = CommandStartedEvent(event);
                for subscriber in &subscribers.0 {
                    subscriber.command_started(&event)?;
                }
            }
            CommandEvent::Succeeded(event) => {
                let database = database(&databases, event.request_id);
                let event = CommandSucceededEvent { event, database };
                for subscriber in &subscribers.0 {
                    subscriber.command_succeeded(&event)?;
                }
            }
            CommandEvent::Failed(event) => {
                let database = database(&databases, event.request_id);
                let event = CommandFailedEvent { event, database };
                for subscriber in &subscribers.0 {
                    subscriber.command_failed(&event)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}
