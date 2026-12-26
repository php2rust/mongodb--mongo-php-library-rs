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
use std::time::Duration;

use mongodb::bson::oid::ObjectId as Oid;
use mongodb::bson::{self};
use mongodb::event::command::{
    CommandEvent, CommandFailedEvent as DriverFailed, CommandStartedEvent as DriverStarted,
    CommandSucceededEvent as DriverSucceeded, ConnectionInfo,
};
use php2rs_compatibility_tools::value::{Thrown, Value};

use super::error::from_command_error;
use crate::bson::{ObjectId, TypeMap, to_php};
use crate::exception;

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
pub struct CommandStartedEvent {
    event: DriverStarted,
    operation: i64,
}

/// `MongoDB\Driver\Monitoring\CommandSucceededEvent`.
#[derive(Debug, Clone)]
pub struct CommandSucceededEvent {
    event: Succeeded,
    operation: i64,
    database: String,
}

/// What the driver's event says.
#[derive(Debug, Clone)]
struct Succeeded {
    duration: Duration,
    reply: bson::Document,
    command_name: String,
    request_id: i32,
    connection: ConnectionInfo,
    service_id: Option<Oid>,
}

impl From<DriverSucceeded> for Succeeded {
    fn from(event: DriverSucceeded) -> Self {
        Self {
            duration: event.duration,
            reply: event.reply,
            command_name: event.command_name,
            request_id: event.request_id,
            connection: event.connection,
            service_id: event.service_id,
        }
    }
}

/// Whether the replies of the servers count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Replies {
    Used,
    /// The write concern is unacknowledged.
    Ignored,
}

impl Replies {
    /// What the subscribers see: an ignored reply is a success, and the
    /// command has no session. (The Rust driver sends a session, and waits
    /// for the reply.)
    fn show(self, event: CommandEvent) -> Shown {
        match event {
            CommandEvent::Started(mut event) => {
                if self == Self::Ignored {
                    event.command.remove("lsid");
                }
                Shown::Started(event)
            }
            CommandEvent::Succeeded(event) => {
                let mut event = Succeeded::from(event);
                if self == Self::Ignored {
                    event.reply = unacknowledged_reply();
                }
                Shown::Succeeded(event)
            }
            CommandEvent::Failed(event)
                if self == Self::Ignored && event.failure.server_response().is_some() =>
            {
                Shown::Succeeded(Succeeded {
                    duration: event.duration,
                    reply: unacknowledged_reply(),
                    command_name: event.command_name,
                    request_id: event.request_id,
                    connection: event.connection,
                    service_id: event.service_id,
                })
            }
            CommandEvent::Failed(event) => Shown::Failed(event),
            _ => Shown::Nothing,
        }
    }
}

/// An event for the subscribers.
enum Shown {
    Started(DriverStarted),
    Succeeded(Succeeded),
    Failed(DriverFailed),
    Nothing,
}

/// What libmongoc gives as the reply of an unacknowledged command.
pub(super) fn unacknowledged_reply() -> bson::Document {
    bson::doc! { "ok": 1_i32 }
}

/// `MongoDB\Driver\Monitoring\CommandFailedEvent`.
#[derive(Debug, Clone)]
pub struct CommandFailedEvent {
    event: DriverFailed,
    operation: i64,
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
            const fn connection(&self) -> &ConnectionInfo {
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

            /// `getOperationId()`: the commands of one operation have the
            /// same number. As in PHP, it is 0 for the commands of
            /// `executeBulkWrite()`, and for the next batches of a cursor
            /// that a command opened.
            pub fn operation_id(&self) -> String {
                self.operation.to_string()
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
            pub const fn server_connection_id(&self) -> Option<i64> {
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

common_accessors!(CommandStartedEvent, |this| this.event, this.event.db);
common_accessors!(CommandSucceededEvent, |this| this.event, this.database);
common_accessors!(CommandFailedEvent, |this| this.event, this.database);

impl CommandStartedEvent {
    /// `getCommand()`: the command document.
    pub fn command(&self) -> Result<Value, Thrown> {
        to_php(&self.event.command, &TypeMap::default())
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
        from_command_error(
            &self.event.failure,
            &self.event.command_name,
            &self.database,
        )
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

/// `MongoDB\Driver\Monitoring\LogSubscriber`.
pub trait LogSubscriber: Send + Sync {
    /// `log($level, $domain, $message)`.
    fn log(&self, level: i64, domain: &str, message: &str) -> Result<(), Thrown>;
}

/// The levels of `MongoDB\Driver\Monitoring\LogSubscriber`.
pub mod log_level {
    /// `LogSubscriber::LEVEL_ERROR`.
    pub const ERROR: i64 = 0;
    /// `LogSubscriber::LEVEL_CRITICAL`.
    pub const CRITICAL: i64 = 1;
    /// `LogSubscriber::LEVEL_WARNING`.
    pub const WARNING: i64 = 2;
    /// `LogSubscriber::LEVEL_MESSAGE`.
    pub const MESSAGE: i64 = 3;
    /// `LogSubscriber::LEVEL_INFO`.
    pub const INFO: i64 = 4;
    /// `LogSubscriber::LEVEL_DEBUG`.
    pub const DEBUG: i64 = 5;
}

/// A shared [`LogSubscriber`].
pub type SharedLogSubscriber = Arc<dyn LogSubscriber>;

thread_local! {
    static LOG: RefCell<Vec<SharedLogSubscriber>> = RefCell::default();
}

/// `MongoDB\Driver\Monitoring\addSubscriber($subscriber)` with a log
/// subscriber.
pub fn add_log_subscriber(subscriber: SharedLogSubscriber) {
    LOG.with_borrow_mut(|log| {
        if !log.iter().any(|known| Arc::ptr_eq(known, &subscriber)) {
            log.push(subscriber);
        }
    });
}

/// `MongoDB\Driver\Monitoring\removeSubscriber($subscriber)` with a log
/// subscriber.
pub fn remove_log_subscriber(subscriber: &SharedLogSubscriber) {
    LOG.with_borrow_mut(|log| log.retain(|known| !Arc::ptr_eq(known, subscriber)));
}

/// `MongoDB\Driver\Monitoring\mongoc_log($level, $domain, $message)`: the
/// subscribers do not receive the trace level, 6.
pub fn mongoc_log(level: i64, domain: &str, message: &str) -> Result<(), Thrown> {
    if !(0..=6).contains(&level) {
        return Err(exception::invalid_argument(format!(
            "Expected level to be >= 0 and <= 6, {level} given"
        )));
    }
    if level > log_level::DEBUG {
        return Ok(());
    }
    // A subscriber can add or remove subscribers.
    for subscriber in LOG.with_borrow(Clone::clone) {
        subscriber.log(level, domain, message)?;
    }
    Ok(())
}

/// The message of libmongoc for a host that is not a MongoDB server.
pub(super) fn log_non_genuine_host(host: &str) -> Result<bool, Thrown> {
    let host = host.to_ascii_lowercase();
    let is_in = |suffixes: &[&str]| suffixes.iter().any(|suffix| host.ends_with(suffix));
    let (name, page) = if is_in(&[".cosmos.azure.com"]) {
        ("CosmosDB", "cosmosdb")
    } else if is_in(&[".docdb.amazonaws.com", ".docdb-elastic.amazonaws.com"]) {
        ("DocumentDB", "documentdb")
    } else {
        return Ok(false);
    };
    mongoc_log(
        log_level::INFO,
        "mongoc",
        &format!(
            "You appear to be connected to a {name} cluster. For more information regarding feature compatibility and support please visit https://www.mongodb.com/supportability/{page}"
        ),
    )?;
    Ok(true)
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
pub(super) fn dispatch(
    events: Vec<CommandEvent>,
    operation: i64,
    replies: Replies,
    subscribers: &Subscribers,
) -> Result<(), Thrown> {
    // The Rust driver gives the database only when a command starts.
    let mut databases: Vec<(i32, String)> = Vec::new();
    let database = |databases: &[(i32, String)], id: i32| {
        databases
            .iter()
            .find(|(request, _)| *request == id)
            .map_or_default(|(_, database)| database.clone())
    };
    for event in events {
        match replies.show(event) {
            Shown::Started(event) => {
                databases.push((event.request_id, event.db.clone()));
                let event = CommandStartedEvent { event, operation };
                for subscriber in &subscribers.0 {
                    subscriber.command_started(&event)?;
                }
            }
            Shown::Succeeded(event) => {
                let database = database(&databases, event.request_id);
                let event = CommandSucceededEvent {
                    event,
                    operation,
                    database,
                };
                for subscriber in &subscribers.0 {
                    subscriber.command_succeeded(&event)?;
                }
            }
            Shown::Failed(event) => {
                let database = database(&databases, event.request_id);
                let event = CommandFailedEvent {
                    event,
                    operation,
                    database,
                };
                for subscriber in &subscribers.0 {
                    subscriber.command_failed(&event)?;
                }
            }
            Shown::Nothing => {}
        }
    }
    Ok(())
}
