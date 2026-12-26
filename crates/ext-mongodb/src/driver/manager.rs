//! `MongoDB\Driver\Manager` and `MongoDB\Driver\Server`.
//!
//! Upstream: none

#[expect(clippy::disallowed_types, reason = "the driver's type of a predicate")]
use std::sync::Arc;

use mongodb::ServerType;
use mongodb::bson::{self, Bson};
use mongodb::error::{Error, ErrorKind};
use mongodb::options::{
    Acknowledgment, ClientOptions, DriverInfo, ReadConcernLevel, SelectionCriteria,
};
use mongodb::sync::{Client, ClientSession};
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, Thrown, Value, numeric, ops,
};

use super::bulk_write::Write;
use super::bulk_write_command::Outcome;
use super::command::object_option;
use super::cursor::{CursorSession, GetMore, cursor_reply};
use super::error::{from_driver_error, with_labels};
use super::monitoring::{Subscriber, host_and_port};
use super::observer::{Observer, address_name};
use super::{
    BulkWrite, BulkWriteCommand, BulkWriteCommandResult, ClientEncryption, Command, Cursor, Query,
    ReadConcern, ReadPreference, ServerApi, Session, WValue, WriteConcern, WriteConcernError,
    WriteError, WriteResult, monitoring,
};
use crate::bson::{TypeMap, to_php, to_php_value};
use crate::exception;

/// The commands whose reply is a cursor: they run in a session of their
/// own, which the cursor keeps for its getMore commands.
const CURSOR_COMMANDS: [&str; 5] = [
    "aggregate",
    "find",
    "listCollections",
    "listIndexes",
    "listSearchIndexes",
];

/// The commands that read and that run once more after some errors.
const RETRYABLE_READS: [&str; 6] = [
    "aggregate",
    "count",
    "distinct",
    "find",
    "listCollections",
    "listIndexes",
];

/// The server errors of a read that can run once more.
const RETRYABLE_READ_CODES: [i32; 13] = [
    6, 7, 89, 91, 134, 189, 262, 9001, 10107, 11600, 11602, 13435, 13436,
];

/// The largest number of writes and the largest size of a write command.
const MAX_WRITE_BATCH: usize = 100_000;
const MAX_MESSAGE_BYTES: usize = 48_000_000 - 16_384;

/// `MongoDB\Driver\Manager`: a connection pool for a connection string.
///
/// Servers are selected when an operation runs, as with libmongoc, so a
/// server that cannot be reached fails the first operation.
#[derive(Debug, Clone)]
pub struct Manager {
    client: Client,
    observer: Observer,
    /// The server that runs the commands, if there is one only.
    pinned: Option<String>,
    address: String,
    uri: String,
    retry_reads: bool,
    write_concern: WriteConcern,
    read_concern: ReadConcern,
    read_preference: ReadPreference,
}

/// The commands that wait for the operation time of a session with causal
/// consistency.
const CAUSAL_READS: [&str; 4] = ["aggregate", "count", "distinct", "find"];

/// The sizes of a cursor's batches.
#[derive(Clone, Copy)]
struct Batches {
    size: i64,
    limit: i64,
    max_await_time_ms: Option<i64>,
}

/// The execute options: a session, and the concerns of the operation.
#[derive(Default)]
struct ExecuteOptions<'a> {
    session: Option<&'a Session>,
    read_preference: Option<&'a ReadPreference>,
    write_concern: Option<&'a WriteConcern>,
    read_concern: Option<&'a ReadConcern>,
}

impl<'a> ExecuteOptions<'a> {
    fn parse(options: &'a PhpArray) -> Result<Self, Thrown> {
        Ok(Self {
            session: object_option(options, "session", Session::CLASS)?,
            read_preference: object_option(options, "readPreference", ReadPreference::CLASS)?,
            write_concern: object_option(options, "writeConcern", WriteConcern::CLASS)?,
            read_concern: object_option(options, "readConcern", ReadConcern::CLASS)?,
        })
    }

    fn criteria(&self) -> Result<Option<SelectionCriteria>, Thrown> {
        let Some(preference) = self
            .read_preference
            .filter(|preference| preference.mode() != ReadPreference::PRIMARY)
        else {
            return Ok(None);
        };
        if self.session.is_some_and(Session::is_in_transaction) {
            return Err(Thrown::new(
                exception::RUNTIME_EXCEPTION,
                "Read preference in a transaction must be primary",
                16,
            ));
        }
        Ok(Some(preference.criteria()))
    }

    /// The checks of a write concern with a session.
    fn check_write_concern(&self) -> Result<(), Thrown> {
        let (Some(session), Some(concern)) = (self.session, self.write_concern) else {
            return Ok(());
        };
        if !concern.is_acknowledged() {
            return Err(exception::invalid_argument(
                "Cannot combine \"session\" option with an unacknowledged write concern",
            ));
        }
        if session.is_in_transaction() {
            return Err(Thrown::new(
                exception::INVALID_ARGUMENT_EXCEPTION,
                "Cannot set write concern after starting transaction",
                22,
            ));
        }
        Ok(())
    }
}

/// Any server at `address`.
fn at_address(address: &str) -> SelectionCriteria {
    let address = address.to_owned();
    #[expect(clippy::disallowed_types, reason = "the driver's type of a predicate")]
    SelectionCriteria::Predicate(Arc::new(move |server| {
        address_name(server.address()) == address
    }))
}

/// Whether a read that failed with `error` runs once more.
fn is_retryable_read(error: &Error) -> bool {
    match &*error.kind {
        ErrorKind::Command(command) => RETRYABLE_READ_CODES.contains(&command.code),
        ErrorKind::Io(_) | ErrorKind::ConnectionPoolCleared { .. } => true,
        _ => false,
    }
}

/// The session object of the execute options, kept for cursors.
fn session_object(options: &PhpArray) -> Option<Object> {
    match options.get(&Key::from("session")) {
        Some(Value::Object(object)) if object.downcast_ref::<Session>().is_some() => {
            Some(Object::clone(object))
        }
        _ => None,
    }
}

/// The host names in a connection string, without the ports.
fn uri_hosts(uri: &str) -> impl Iterator<Item = &str> {
    let (_, rest) = uri.split_once("://").unwrap_or_default();
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    let hosts = authority
        .rsplit_once('@')
        .map_or(authority, |(_, hosts)| hosts);
    hosts
        .split(',')
        .map(|host| host.split_once(':').map_or(host, |(name, _)| name))
}

/// The connection string with `uri_options` added to its query: strings
/// percent-encoded, booleans as `true`/`false`; arrays are skipped.
fn with_uri_options(uri: &str, uri_options: &PhpArray) -> String {
    let mut query = Vec::new();
    for (key, value) in uri_options {
        let text = match value {
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => numeric::float_to_string(*f),
            Value::String(s) => percent_encode(&s.to_string_lossy()),
            _ => continue,
        };
        query.push(format!("{}={text}", String::from_utf8_lossy(&key.bytes())));
    }
    if query.is_empty() {
        return uri.to_owned();
    }
    let mut uri = uri.to_owned();
    if uri.contains('?') {
        uri.push('&');
    } else {
        let hosts_start = uri.find("://").map_or(0, |index| index + 3);
        if !uri[hosts_start..].contains('/') {
            uri.push('/');
        }
        uri.push('?');
    }
    uri.push_str(&query.join("&"));
    uri
}

/// A byte as two upper-case hex digits.
fn hex_byte(byte: u8) -> String {
    format!("{byte:02X}")
}

/// `rawurlencode()`.
fn percent_encode(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push_str(&hex_byte(byte));
        }
    }
    encoded
}

/// The database and collection of a namespace (`db.collection`).
fn split_namespace(namespace: &str) -> Result<(&str, &str), Thrown> {
    namespace
        .split_once('.')
        .filter(|(database, collection)| !database.is_empty() && !collection.is_empty())
        .ok_or_else(|| {
            exception::invalid_argument(format!("Invalid namespace provided: {namespace}"))
        })
}

/// An integer of a reply.
fn reply_int(document: &bson::Document, key: &str) -> i64 {
    match document.get(key) {
        Some(Bson::Int32(n)) => i64::from(*n),
        Some(Bson::Int64(n)) => *n,
        #[expect(clippy::cast_possible_truncation, reason = "a count")]
        Some(Bson::Double(n)) => *n as i64,
        _ => 0,
    }
}

/// The `driver` option: strings for the handshake.
fn driver_info(options: &PhpArray) -> Result<DriverInfo, Thrown> {
    let string = |name: &str| match options.get(&Key::from(name)) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.to_string_lossy().into_owned())),
        Some(other) => Err(exception::invalid_argument(format!(
            "Expected \"{name}\" handshake option to be a string, {} given",
            other.debug_type()
        ))),
    };
    let (name, version, platform) = (string("name")?, string("version")?, string("platform")?);
    let mut info = DriverInfo::builder().name(name.unwrap_or_default()).build();
    info.version = version;
    info.platform = platform;
    Ok(info)
}

impl Manager {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Manager";

    /// `new Manager($uri, $uriOptions)`: the connection is made when an
    /// operation runs. The URI options are added to the connection
    /// string's query (an option there is overridden).
    pub fn new(uri: Option<&str>, uri_options: &PhpArray) -> Result<Self, Thrown> {
        Self::create(uri, uri_options, None, None)
    }

    fn create(
        uri: Option<&str>,
        uri_options: &PhpArray,
        driver: Option<DriverInfo>,
        server_api: Option<ServerApi>,
    ) -> Result<Self, Thrown> {
        let uri = uri.unwrap_or("mongodb://127.0.0.1/");
        if !uri.starts_with("mongodb://") && !uri.starts_with("mongodb+srv://") {
            return Err(exception::invalid_argument(
                "Failed to parse MongoDB URI: Invalid URI scheme. Expected one of \"mongodb://\" or \"mongodb+srv://\".",
            ));
        }
        for host in uri_hosts(uri) {
            if monitoring::log_non_genuine_host(host)? {
                break;
            }
        }
        let full_uri = with_uri_options(uri, uri_options);
        let mut options = ClientOptions::parse(full_uri.as_str())
            .run()
            .map_err(|error| {
                exception::invalid_argument(format!(
                    "Failed to parse MongoDB URI: '{uri}'. {error}."
                ))
            })?;
        let write_concern =
            options
                .write_concern
                .as_ref()
                .map_or_else(WriteConcern::default, |concern| {
                    WriteConcern::from_parts(
                        concern.w.as_ref().map(|w| match w {
                            Acknowledgment::Nodes(nodes) => WValue::Nodes(i64::from(*nodes)),
                            Acknowledgment::Majority => {
                                WValue::Tag(WriteConcern::MAJORITY.to_owned())
                            }
                            Acknowledgment::Custom(tag) => WValue::Tag(tag.clone()),
                            _ => WValue::Nodes(1),
                        }),
                        concern.w_timeout.map_or(0, |timeout| {
                            i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX)
                        }),
                        concern.journal,
                    )
                });
        let read_concern =
            options
                .read_concern
                .as_ref()
                .map_or_else(ReadConcern::default, |concern| {
                    ReadConcern::new(Some(match &concern.level {
                        ReadConcernLevel::Majority => ReadConcern::MAJORITY,
                        ReadConcernLevel::Linearizable => ReadConcern::LINEARIZABLE,
                        ReadConcernLevel::Available => ReadConcern::AVAILABLE,
                        ReadConcernLevel::Snapshot => ReadConcern::SNAPSHOT,
                        ReadConcernLevel::Custom(level) => level.as_str(),
                        _ => ReadConcern::LOCAL,
                    }))
                });
        let address = options.hosts.first().map_or_default(address_name);
        let read_preference = match &options.selection_criteria {
            Some(SelectionCriteria::ReadPreference(preference)) => {
                ReadPreference::from_driver(preference)
            }
            _ => ReadPreference::default(),
        };
        let retry_reads = options.retry_reads.unwrap_or(true);
        options.driver_info = driver.or(options.driver_info);
        options.server_api = server_api.map(ServerApi::to_driver);
        let observer = Observer::default();
        observer.install(&mut options);
        let client = Client::with_options(options).map_err(|error| from_driver_error(&error))?;
        Ok(Self {
            client,
            observer,
            pinned: None,
            address,
            uri: uri.to_owned(),
            retry_reads,
            write_concern,
            read_concern,
            read_preference,
        })
    }

    /// `new Manager($uri, $uriOptions, $driverOptions)`: the `driver`
    /// option adds a name, a version and a platform to the handshake, and
    /// `serverApi` is a [`ServerApi`].
    /// `autoEncryption` is refused, as by an extension that was compiled
    /// without libmongocrypt.
    pub fn with_driver_options(
        uri: Option<&str>,
        uri_options: &PhpArray,
        driver_options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if driver_options.get(&Key::from("autoEncryption")).is_some() {
            return Err(exception::invalid_argument(
                "Cannot enable automatic field-level encryption. Please recompile with support for libmongocrypt using the with-mongodb-client-side-encryption configure switch.",
            ));
        }
        let driver = match driver_options.get(&Key::from("driver")) {
            None => None,
            Some(Value::Array(driver)) => Some(driver_info(driver)?),
            Some(other) => {
                return Err(exception::invalid_argument(format!(
                    "Expected \"driver\" driver option to be an array, {} given",
                    other.debug_type()
                )));
            }
        };
        let server_api = driver_options
            .get(&Key::from("serverApi"))
            .map(|value| {
                let object = value.as_object();
                object
                    .and_then(|object| object.downcast_ref::<ServerApi>())
                    .copied()
                    .ok_or_else(|| {
                        exception::invalid_argument(format!(
                            "Expected \"serverApi\" driver option to be MongoDB\\Driver\\ServerApi, {} given",
                            value.debug_type()
                        ))
                    })
            })
            .transpose()?;
        Self::create(uri, uri_options, driver, server_api)
    }

    /// `createClientEncryption($options)`: always an error, as with an
    /// extension that was compiled without libmongocrypt.
    pub fn create_client_encryption(
        &self,
        _options: &PhpArray,
    ) -> Result<Box<dyn ClientEncryption>, Thrown> {
        Err(exception::runtime(
            "Cannot configure clientEncryption object. Please recompile with support for libmongocrypt using the with-mongodb-client-side-encryption configure switch.",
        ))
    }

    /// The connection string.
    pub fn uri(&self) -> &str {
        &self.uri
    }

    /// `getWriteConcern()`.
    pub const fn write_concern(&self) -> &WriteConcern {
        &self.write_concern
    }

    /// `getReadConcern()`.
    pub const fn read_concern(&self) -> &ReadConcern {
        &self.read_concern
    }

    /// `getReadPreference()`.
    pub const fn read_preference(&self) -> &ReadPreference {
        &self.read_preference
    }

    /// `addSubscriber($subscriber)`: the subscriber receives the command
    /// events of this manager.
    pub fn add_subscriber(&self, subscriber: Subscriber) -> Result<(), Thrown> {
        self.observer.add_subscriber(subscriber)
    }

    /// `removeSubscriber($subscriber)`.
    pub fn remove_subscriber(&self, subscriber: &Subscriber) -> Result<(), Thrown> {
        self.observer.remove_subscriber(subscriber)
    }

    /// `$this === $other`: a clone, or the manager of a server, is the
    /// same object.
    pub fn is_same(&self, other: &Self) -> bool {
        self.observer.is_same(&other.observer)
    }

    /// `startSession($options)`.
    pub fn start_session(&self, options: &PhpArray) -> Result<Session, Thrown> {
        Session::start(&self.client, self.observer.clone(), options)
    }

    /// `getServers()`: the servers that the manager knows. It knows none
    /// before its first operation.
    pub fn servers(&self) -> Result<Vec<Server>, Thrown> {
        Ok(self
            .observer
            .servers()?
            .into_iter()
            .map(|server| self.server(server.address, server.server_type))
            .collect())
    }

    /// The server at `address`.
    fn server(&self, address: String, server_type: ServerType) -> Server {
        Server {
            manager: Self {
                pinned: Some(address.clone()),
                ..self.clone()
            },
            address,
            server_type,
        }
    }

    /// The server at `address`, with the type that the manager knows.
    fn known_server(&self, address: String) -> Result<Server, Thrown> {
        let server_type = self
            .observer
            .servers()?
            .into_iter()
            .find(|server| server.address == address)
            .map_or(ServerType::Unknown, |server| server.server_type);
        Ok(self.server(address, server_type))
    }

    /// `selectServer($readPreference)`: a server for the read preference
    /// (default: primary). The connection is made if there is none.
    pub fn select_server(
        &self,
        read_preference: Option<&ReadPreference>,
    ) -> Result<Server, Thrown> {
        if let Some(address) = &self.pinned {
            return self.known_server(address.clone());
        }
        let criteria = read_preference
            .filter(|preference| preference.mode() != ReadPreference::PRIMARY)
            .map(ReadPreference::criteria);
        self.client
            .database("admin")
            .run_command(bson::doc! { "hello": 1 })
            .optional(criteria, |action, criteria| {
                action.selection_criteria(criteria)
            })
            .run()
            .map_err(|error| from_driver_error(&error))?;
        let address = self
            .observer
            .last_address()?
            .unwrap_or_else(|| self.address.clone());
        self.known_server(address)
    }

    /// The criteria of a command: the given ones, or the pinned server.
    fn criteria(&self, criteria: Option<SelectionCriteria>) -> Option<SelectionCriteria> {
        self.pinned.as_deref().map(at_address).or(criteria)
    }

    /// Runs `command` in no session of the caller.
    pub(crate) fn run_plain(
        &self,
        database: &str,
        command: bson::Document,
        criteria: Option<SelectionCriteria>,
    ) -> Result<bson::Document, Thrown> {
        self.retry(&command, |command| {
            self.client
                .database(database)
                .run_command(command)
                .optional(self.criteria(criteria.clone()), |action, criteria| {
                    action.selection_criteria(criteria)
                })
                .run()
        })
    }

    /// Runs `command` in `session`.
    pub(crate) fn run_in_session(
        &self,
        database: &str,
        command: bson::Document,
        criteria: Option<SelectionCriteria>,
        session: &mut ClientSession,
    ) -> Result<bson::Document, Thrown> {
        self.retry(&command, |command| {
            self.client
                .database(database)
                .run_command(command)
                .optional(self.criteria(criteria.clone()), |action, criteria| {
                    action.selection_criteria(criteria)
                })
                .session(&mut *session)
                .run()
        })
    }

    /// Runs `run` and calls the subscribers. A read runs once more after
    /// a network error or an error of a server that changes its state.
    fn retry(
        &self,
        command: &bson::Document,
        mut run: impl FnMut(bson::Document) -> Result<bson::Document, Error>,
    ) -> Result<bson::Document, Thrown> {
        let retryable = self.retry_reads
            && !command.contains_key("autocommit")
            && command
                .keys()
                .next()
                .is_some_and(|name| RETRYABLE_READS.contains(&name.as_str()))
            && !has_write_stage(command);
        self.observer.observe(|| {
            match run(command.clone()) {
                Err(error) if retryable && is_retryable_read(&error) => run(command.clone()),
                result => result,
            }
            .map_err(|error| from_driver_error(&error))
        })
    }

    /// Runs `command` on `database`, in the session if one is given.
    fn run(
        &self,
        database: &str,
        command: bson::Document,
        options: &ExecuteOptions<'_>,
    ) -> Result<bson::Document, Thrown> {
        let criteria = options.criteria()?;
        let Some(session) = options.session else {
            return self.run_plain(database, command, criteria);
        };
        let reply =
            session.with(|session| self.run_in_session(database, command, criteria, session))?;
        session.record_reply(&reply);
        Ok(reply)
    }

    /// Runs a command that can open a cursor: its session and its server
    /// are kept for the getMore commands.
    fn run_cursor(
        &self,
        database: &str,
        command: bson::Document,
        batches: Batches,
        options: &ExecuteOptions<'_>,
        session_object: Option<Object>,
    ) -> Result<Cursor, Thrown> {
        let (reply, cursor) =
            self.open_cursor(database, command, batches, options, session_object)?;
        check_write_concern_error(&reply)?;
        Ok(cursor)
    }

    /// The reply of a command and its cursor.
    fn open_cursor(
        &self,
        database: &str,
        command: bson::Document,
        batches: Batches,
        options: &ExecuteOptions<'_>,
        session_object: Option<Object>,
    ) -> Result<(bson::Document, Cursor), Thrown> {
        let comment = command.get("comment").cloned();
        let criteria = options.criteria()?;
        let (reply, session, address) =
            if let (Some(session), Some(object)) = (options.session, session_object) {
                let (reply, address) = session.with(|session| {
                    self.observer.watch_session(session.id())?;
                    let reply = self.run_in_session(database, command, criteria, session);
                    Ok((reply?, self.observer.session_address(session.id())?))
                })?;
                session.record_reply(&reply);
                (reply, CursorSession::Given(object), address)
            } else {
                let mut session = self
                    .client
                    .start_session()
                    .causal_consistency(false)
                    .run()
                    .map_err(|error| from_driver_error(&error))?;
                self.observer.watch_session(session.id())?;
                let reply = self.run_in_session(database, command, criteria, &mut session);
                let address = self.observer.session_address(session.id())?;
                (reply?, CursorSession::Own(Box::new(session)), address)
            };
        let server = self.known_server(
            address
                .or_else(|| self.pinned.clone())
                .unwrap_or_else(|| self.address.clone()),
        )?;
        let Some((id, documents)) = cursor_reply(&reply, "firstBatch") else {
            let cursor = Cursor::new(vec![reply.clone()], 0, None, Some(server));
            return Ok((reply, cursor));
        };
        let collection = reply
            .get_document("cursor")
            .ok()
            .and_then(|cursor| cursor.get_str("ns").ok())
            .and_then(|namespace| namespace.split_once('.'))
            .map_or_default(|(_, collection)| collection.to_owned());
        // In a transaction the driver selects the server.
        let manager = if options.session.is_some_and(Session::is_in_transaction) {
            self.clone()
        } else {
            server.manager.clone()
        };
        let more = (id != 0).then(|| GetMore {
            manager,
            database: database.to_owned(),
            collection,
            session: Some(session),
            batch_size: batches.size,
            limit: batches.limit,
            max_await_time_ms: batches.max_await_time_ms,
            comment,
        });
        Ok((reply, Cursor::new(documents, id, more, Some(server))))
    }

    /// Adds the operation time that a read in a session waits for.
    fn add_cluster_time(command: &mut bson::Document, options: &ExecuteOptions<'_>) {
        let reads = command
            .keys()
            .next()
            .is_some_and(|name| CAUSAL_READS.contains(&name.as_str()));
        if reads && let Some(time) = options.session.and_then(Session::after_cluster_time) {
            let mut concern = command
                .get_document("readConcern")
                .cloned()
                .unwrap_or_default();
            concern.insert("afterClusterTime", time);
            command.insert("readConcern", concern);
        }
    }

    /// `executeCommand($db, $command, $options)`: a cursor over the
    /// command's results (a cursor's documents, or the reply).
    pub fn execute_command(
        &self,
        database: &str,
        command: &Command,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        let parsed = ExecuteOptions::parse(options)?;
        parsed.check_write_concern()?;
        let mut document = command.document().clone();
        if document.is_empty() {
            return Err(Thrown::new(
                exception::INVALID_ARGUMENT_EXCEPTION,
                "Empty command document",
                22,
            ));
        }
        if let Some(concern) = parsed.write_concern {
            document.insert("writeConcern", concern.to_document());
        }
        if let Some(concern) = parsed.read_concern.filter(|concern| !concern.is_default()) {
            document.insert("readConcern", concern.to_document());
        }
        Self::add_cluster_time(&mut document, &parsed);
        let name = document.keys().next().cloned().unwrap_or_default();
        if CURSOR_COMMANDS.contains(&name.as_str()) {
            let batches = Batches {
                size: document
                    .get_document("cursor")
                    .map_or(0, |cursor| reply_int(cursor, "batchSize")),
                limit: 0,
                max_await_time_ms: command.max_await_time_ms(),
            };
            return self.run_cursor(
                database,
                document,
                batches,
                &parsed,
                session_object(options),
            );
        }
        let reply = self.run(database, document, &parsed)?;
        check_write_concern_error(&reply)?;
        let server = self
            .observer
            .last_address()?
            .map(|address| self.known_server(address))
            .transpose()?;
        Ok(Cursor::new(vec![reply], 0, None, server))
    }

    /// `executeQuery($namespace, $query, $options)`.
    pub fn execute_query(
        &self,
        namespace: &str,
        query: &Query,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        let (database, collection) = split_namespace(namespace)?;
        let parsed = ExecuteOptions::parse(options)?;
        let mut command = query.command(collection);
        Self::add_cluster_time(&mut command, &parsed);
        let batches = Batches {
            size: query.batch_size(),
            limit: query.limit(),
            max_await_time_ms: query.max_await_time_ms(),
        };
        let cursor =
            self.run_cursor(database, command, batches, &parsed, session_object(options))?;
        cursor.prime()?;
        Ok(cursor)
    }

    /// `executeBulkWrite($namespace, $bulk, $options)`: the writes, as
    /// `insert`, `update` and `delete` commands of consecutive writes.
    ///
    /// A write error throws a `BulkWriteException` (whose `writeResult`
    /// property is the `WriteResult`) with the server's message, or
    /// `Multiple write errors: "...", "..."` for several.
    pub fn execute_bulk_write(
        &self,
        namespace: &str,
        bulk: &BulkWrite,
        options: &PhpArray,
    ) -> Result<WriteResult, Thrown> {
        let (database, collection) = split_namespace(namespace)?;
        if bulk.writes.is_empty() {
            return Err(Thrown::new(
                exception::INVALID_ARGUMENT_EXCEPTION,
                "Cannot do an empty bulk write",
                22,
            ));
        }
        let parsed = ExecuteOptions::parse(options)?;
        parsed.check_write_concern()?;
        let in_transaction = parsed.session.is_some_and(Session::is_in_transaction);
        let write_concern = parsed.write_concern.unwrap_or(&self.write_concern);
        let acknowledged = write_concern.is_acknowledged();
        if !acknowledged
            && bulk.writes.iter().any(
                |write| matches!(write, Write::Update(w) | Write::Delete(w) if w.contains_key("collation")),
            )
        {
            return Err(Thrown::new(
                exception::INVALID_ARGUMENT_EXCEPTION,
                "Cannot set collation for unacknowledged writes",
                22,
            ));
        }
        let mut result = WriteResult {
            acknowledged,
            ..WriteResult::default()
        };
        let mut start = 0;
        while start < bulk.writes.len() {
            let kind = bulk.writes[start].kind();
            let end = batch_end(&bulk.writes, start);
            let statements: Vec<Bson> = bulk.writes[start..end]
                .iter()
                .map(|write| Bson::Document(write.document().clone()))
                .collect();
            let field = match kind {
                "insert" => "documents",
                "update" => "updates",
                _ => "deletes",
            };
            let mut command =
                bson::doc! { kind: collection, field: statements, "ordered": bulk.ordered };
            if !write_concern.is_default() && !in_transaction {
                command.insert("writeConcern", write_concern.to_document());
            }
            if let Some(bypass) = bulk.bypass_document_validation.filter(|_| kind != "delete") {
                command.insert("bypassDocumentValidation", bypass);
            }
            if let Some(comment) = &bulk.comment {
                command.insert("comment", comment.clone());
            }
            if let Some(let_) = bulk.let_.as_ref().filter(|_| kind != "insert") {
                command.insert("let", let_.clone());
            }
            let reply = match self.run(database, command, &parsed) {
                Ok(reply) => reply,
                Err(thrown) => return Err(command_failed(thrown, result)),
            };
            merge_reply(
                &mut result,
                kind,
                i64::try_from(start).unwrap_or(i64::MAX),
                &reply,
            )?;
            if bulk.ordered && !result.write_errors.is_empty() {
                break;
            }
            start = end;
        }
        if let Some(address) = self.observer.last_address()? {
            result.server = Some(self.known_server(address)?);
        }
        if !result.write_errors.is_empty() || result.write_concern_error.is_some() {
            return Err(bulk_write_exception(result));
        }
        Ok(result)
    }

    /// `executeBulkWriteCommand($bulk, $options)`: the writes, as
    /// `bulkWrite` commands (a server has them from version 8.0).
    ///
    /// An error throws a `BulkWriteCommandException`, with the properties
    /// `errorReply`, `partialResult`, `writeErrors` and
    /// `writeConcernErrors`.
    pub fn execute_bulk_write_command(
        &self,
        bulk: &BulkWriteCommand,
        options: &PhpArray,
    ) -> Result<BulkWriteCommandResult, Thrown> {
        let parsed = ExecuteOptions::parse(options)?;
        let in_transaction = parsed.session.is_some_and(Session::is_in_transaction);
        if in_transaction && parsed.write_concern.is_some() {
            return Err(Thrown::new(
                exception::INVALID_ARGUMENT_EXCEPTION,
                "Cannot set write concern after starting a transaction.",
                22,
            ));
        }
        parsed.check_write_concern()?;
        let write_concern = parsed.write_concern.unwrap_or(&self.write_concern);
        let batches = bulk.start(write_concern.is_acknowledged(), MAX_MESSAGE_BYTES)?;
        let mut outcome = Outcome::new(bulk, write_concern.is_acknowledged())?;
        for batch in &batches {
            let mut command = batch.command.clone();
            if !write_concern.is_default() && !in_transaction {
                command.insert("writeConcern", write_concern.to_document());
            }
            let no_limits = Batches {
                size: 0,
                limit: 0,
                max_await_time_ms: None,
            };
            let run = self.open_cursor(
                "admin",
                command,
                no_limits,
                &parsed,
                session_object(options),
            );
            let (reply, cursor) = match run {
                Ok(opened) => opened,
                Err(thrown) => return Err(outcome.failed(thrown)),
            };
            if !write_concern.is_acknowledged() {
                continue;
            }
            cursor.set_parsed_type_map(TypeMap::bson())?;
            outcome.add_reply(&reply)?;
            for result in cursor.documents() {
                match result {
                    Ok(result) => outcome.add_result(batch.start, &result)?,
                    Err(thrown) => return Err(outcome.failed(thrown)),
                }
            }
            if outcome.must_stop() {
                break;
            }
        }
        outcome.finish()
    }

    /// The manager as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

/// The end of the write command that starts at `start`: writes of one
/// kind, in the limits of a command.
fn batch_end(writes: &[Write], start: usize) -> usize {
    let kind = writes[start].kind();
    let mut bytes = 0_usize;
    writes[start..]
        .iter()
        .take(MAX_WRITE_BATCH)
        .enumerate()
        .take_while(|(index, write)| {
            bytes = bytes.saturating_add(write.size());
            write.kind() == kind && (*index == 0 || bytes <= MAX_MESSAGE_BYTES)
        })
        .last()
        .map_or(start + 1, |(index, _)| start + index + 1)
}

/// Whether an `aggregate` command writes (`$merge` or `$out`).
fn has_write_stage(command: &bson::Document) -> bool {
    command
        .get_array("pipeline")
        .ok()
        .and_then(|pipeline| pipeline.last())
        .and_then(Bson::as_document)
        .is_some_and(|stage| stage.contains_key("$merge") || stage.contains_key("$out"))
}

/// The labels of a reply.
fn reply_labels(reply: &bson::Document) -> Vec<String> {
    reply
        .get_array("errorLabels")
        .map_or_default(Vec::as_slice)
        .iter()
        .filter_map(|label| label.as_str().map(str::to_owned))
        .collect()
}

/// The `CommandException` of a reply with a write concern error.
fn check_write_concern_error(reply: &bson::Document) -> Result<(), Thrown> {
    let Ok(error) = reply.get_document("writeConcernError") else {
        return Ok(());
    };
    let thrown = exception::command(
        format!(
            "Write Concern error: {}",
            error.get_str("errmsg").unwrap_or_default()
        ),
        reply_int(error, "code"),
        to_php(reply, &TypeMap::default())?,
    );
    Err(with_labels(thrown, reply_labels(reply)))
}

/// The `BulkWriteException` of a write command that failed as a whole:
/// with the server's message, or after the exception of another error.
fn command_failed(thrown: Thrown, result: WriteResult) -> Thrown {
    let labels: Vec<String> = match thrown.property("errorLabels") {
        Some(Value::Array(labels)) => labels
            .values()
            .filter_map(|label| ops::to_string(label).ok())
            .map(|label| label.to_string_lossy().into_owned())
            .collect(),
        _ => Vec::new(),
    };
    let server = exception::is_a(&thrown.class, exception::SERVER_EXCEPTION);
    if !server && exception::is_a(&thrown.class, exception::INVALID_ARGUMENT_EXCEPTION) {
        return thrown;
    }
    let result = Value::new_object(result);
    let failed = if server {
        Thrown::new(
            exception::BULK_WRITE_EXCEPTION,
            thrown.message.clone(),
            thrown.code,
        )
    } else {
        Thrown::new(
            exception::BULK_WRITE_EXCEPTION,
            format!(
                "Bulk write failed due to previous {}: {}",
                thrown.class,
                thrown.message.to_string_lossy()
            ),
            thrown.code,
        )
        .append_previous(thrown)
    };
    with_labels(failed, labels).with_property("writeResult", result)
}

/// Adds the counts and errors of a write command's `reply` to `result`;
/// `offset` is the position of the command's first write in the bulk write.
fn merge_reply(
    result: &mut WriteResult,
    kind: &str,
    offset: i64,
    reply: &bson::Document,
) -> Result<(), Thrown> {
    let n = reply_int(reply, "n");
    let upserted = reply.get_array("upserted").map_or_default(Vec::as_slice);
    match kind {
        "insert" => result.inserted += n,
        "update" => {
            let upserted_count = i64::try_from(upserted.len()).unwrap_or(0);
            result.matched += n - upserted_count;
            result.modified += reply_int(reply, "nModified");
            for entry in upserted {
                if let Bson::Document(entry) = entry {
                    let id = entry
                        .get("_id")
                        .map_or(Ok(Value::Null), |id| to_php_value(id, &TypeMap::default()))?;
                    result
                        .upserted
                        .push((offset + reply_int(entry, "index"), id));
                }
            }
        }
        _ => result.deleted += n,
    }
    result.labels.extend(reply_labels(reply));
    if let Ok(errors) = reply.get_array("writeErrors") {
        for error in errors {
            if let Bson::Document(error) = error {
                result.write_errors.push(WriteError {
                    code: reply_int(error, "code"),
                    index: offset + reply_int(error, "index"),
                    message: error.get_str("errmsg").unwrap_or_default().to_owned(),
                    info: error
                        .get_document("errInfo")
                        .ok()
                        .map(|info| to_php(info, &TypeMap::default()))
                        .transpose()?,
                });
            }
        }
    }
    if let Ok(error) = reply.get_document("writeConcernError") {
        result.write_concern_error = Some(WriteConcernError {
            code: reply_int(error, "code"),
            message: error.get_str("errmsg").unwrap_or_default().to_owned(),
            info: error
                .get_document("errInfo")
                .ok()
                .map(|info| to_php(info, &TypeMap::default()))
                .transpose()?,
        });
    }
    Ok(())
}

/// The `BulkWriteException` of a write result with errors.
fn bulk_write_exception(result: WriteResult) -> Thrown {
    let (message, code) = match result.write_errors.as_slice() {
        [error] => (error.message.clone(), error.code),
        [] => {
            let error = result.write_concern_error.as_ref();
            (
                error.map_or_default(|error| error.message.clone()),
                error.map_or(0, |error| error.code),
            )
        }
        errors @ [first, ..] => (
            format!(
                "Multiple write errors: {}",
                errors
                    .iter()
                    .map(|error| format!("\"{}\"", error.message))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            first.code,
        ),
    };
    with_labels(
        Thrown::new(exception::BULK_WRITE_EXCEPTION, message, code),
        result.labels.iter().cloned(),
    )
    .with_property("writeResult", Value::new_object(result))
}

/// Sets an option of a driver action when `value` is set.
trait Optional: Sized {
    fn optional<T>(self, value: Option<T>, set: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(value) => set(self, value),
            None => self,
        }
    }
}

impl<T> Optional for T {}

impl PhpObject for Manager {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("uri", Value::from(self.uri.as_str()))])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getwriteconcern" => self.write_concern.clone().object(),
            "getreadconcern" => self.read_concern.clone().object(),
            "getreadpreference" => self.read_preference.clone().object(),
            "getservers" => {
                return Some(self.servers().map(|servers| {
                    Value::Array(PhpArray::list(servers.into_iter().map(Value::new_object)))
                }));
            }
            _ => return None,
        }))
    }
}

/// `MongoDB\Driver\Server`: a server of the topology. The operations run
/// on the server through [`Server::manager()`].
#[derive(Debug, Clone)]
pub struct Server {
    manager: Manager,
    address: String,
    server_type: ServerType,
}

impl Server {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Server";
    /// `Server::TYPE_UNKNOWN`.
    pub const TYPE_UNKNOWN: i64 = 0;
    /// `Server::TYPE_STANDALONE`.
    pub const TYPE_STANDALONE: i64 = 1;
    /// `Server::TYPE_MONGOS`.
    pub const TYPE_MONGOS: i64 = 2;
    /// `Server::TYPE_POSSIBLE_PRIMARY`.
    pub const TYPE_POSSIBLE_PRIMARY: i64 = 3;
    /// `Server::TYPE_RS_PRIMARY`.
    pub const TYPE_RS_PRIMARY: i64 = 4;
    /// `Server::TYPE_RS_SECONDARY`.
    pub const TYPE_RS_SECONDARY: i64 = 5;
    /// `Server::TYPE_RS_ARBITER`.
    pub const TYPE_RS_ARBITER: i64 = 6;
    /// `Server::TYPE_RS_OTHER`.
    pub const TYPE_RS_OTHER: i64 = 7;
    /// `Server::TYPE_RS_GHOST`.
    pub const TYPE_RS_GHOST: i64 = 8;
    /// `Server::TYPE_LOAD_BALANCER`.
    pub const TYPE_LOAD_BALANCER: i64 = 9;

    /// A manager whose operations all run on this server.
    pub const fn manager(&self) -> &Manager {
        &self.manager
    }

    /// `getHost()`.
    pub fn host(&self) -> &str {
        host_and_port(&self.address).0
    }

    /// `getPort()`.
    pub fn port(&self) -> i64 {
        host_and_port(&self.address).1
    }

    /// `getType()`.
    pub const fn server_type(&self) -> i64 {
        match self.server_type {
            ServerType::Standalone => Self::TYPE_STANDALONE,
            ServerType::Mongos => Self::TYPE_MONGOS,
            ServerType::RsPrimary => Self::TYPE_RS_PRIMARY,
            ServerType::RsSecondary => Self::TYPE_RS_SECONDARY,
            ServerType::RsArbiter => Self::TYPE_RS_ARBITER,
            ServerType::RsOther => Self::TYPE_RS_OTHER,
            ServerType::RsGhost => Self::TYPE_RS_GHOST,
            ServerType::LoadBalancer => Self::TYPE_LOAD_BALANCER,
            _ => Self::TYPE_UNKNOWN,
        }
    }

    /// `isPrimary()`.
    pub const fn is_primary(&self) -> bool {
        matches!(self.server_type, ServerType::RsPrimary)
    }

    /// `isSecondary()`.
    pub const fn is_secondary(&self) -> bool {
        matches!(self.server_type, ServerType::RsSecondary)
    }

    /// The server's `hello` reply.
    fn hello(&self) -> Result<bson::Document, Thrown> {
        self.manager
            .client
            .database("admin")
            .run_command(bson::doc! { "hello": 1 })
            .selection_criteria(at_address(&self.address))
            .run()
            .map_err(|error| from_driver_error(&error))
    }

    /// `getInfo()`: the server's `hello` reply.
    pub fn info(&self) -> Result<Value, Thrown> {
        to_php(&self.hello()?, &TypeMap::all_arrays())
    }

    /// The oldest and the newest wire version that the server has.
    pub fn wire_versions(&self) -> Result<(i64, i64), Thrown> {
        let hello = self.hello()?;
        Ok((
            reply_int(&hello, "minWireVersion"),
            reply_int(&hello, "maxWireVersion"),
        ))
    }
}

impl PhpObject for Server {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let is = |server_type| Value::Bool(self.server_type == server_type);
        PhpArray::from_iter([
            ("host", Value::from(self.host())),
            ("port", Value::Int(self.port())),
            ("type", Value::Int(self.server_type())),
            ("is_primary", is(ServerType::RsPrimary)),
            ("is_secondary", is(ServerType::RsSecondary)),
            ("is_arbiter", is(ServerType::RsArbiter)),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(match name.to_ascii_lowercase().as_str() {
            "gethost" => Ok(Value::from(self.host())),
            "getport" => Ok(Value::Int(self.port())),
            "gettype" => Ok(Value::Int(self.server_type())),
            "getinfo" => self.info(),
            "isprimary" => Ok(Value::Bool(self.is_primary())),
            "issecondary" => Ok(Value::Bool(self.is_secondary())),
            "isarbiter" => Ok(Value::Bool(self.server_type == ServerType::RsArbiter)),
            _ => return None,
        })
    }
}
