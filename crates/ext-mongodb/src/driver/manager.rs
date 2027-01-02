//! `MongoDB\Driver\Manager` and `MongoDB\Driver\Server`.
//!
//! Upstream: none

use std::borrow::Cow;
use std::ops::Range;
#[expect(clippy::disallowed_types, reason = "the driver's type of a predicate")]
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use mongodb::ServerType;
use mongodb::bson::{self, Bson};
use mongodb::error::{Error, ErrorKind};
use mongodb::options::{
    Acknowledgment, ClientOptions, DriverInfo, ReadConcernLevel, SelectionCriteria,
    ServerMonitoringMode,
};
use mongodb::sync::{Client, ClientSession};
use php2rs_compatibility_tools::value::random::random_int;
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, Thrown, Value, numeric, ops, php_array,
};

use super::bulk_write::Write;
use super::bulk_write_command::{
    MAX_COMMAND, MAX_DOCUMENT, MAX_MESSAGE, Outcome, element_overhead,
};
use super::command::object_option;
use super::cursor::{CursorSession, GetMore, cursor_reply};
use super::error::{from_command_error, from_driver_error, is_network_error, with_labels};
use super::monitoring::{Subscriber, host_and_port, unacknowledged_reply};
use super::observer::{Delivery, Observer, Operation, address_name};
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

/// The server errors of a read that can run once more.
const RETRYABLE_READ_CODES: [i32; 13] = [
    6, 7, 89, 91, 134, 189, 262, 9001, 10107, 11600, 11602, 13435, 13436,
];

/// The largest number of writes in a write command.
const MAX_WRITE_BATCH: usize = 100_000;
/// The largest write of a message: a document of 16 MiB, and 16 KiB for the
/// other fields of an update.
const LARGEST_WRITE: usize = MAX_DOCUMENT + 16 * 1024;
/// `MONGOC_ERROR_BSON_INVALID`.
const BSON_INVALID: i64 = 18;

/// `MongoDB\Driver\Manager`: a connection pool for a connection string.
///
/// Servers are selected when an operation runs, as with libmongoc, so a
/// server that cannot be reached fails the first operation.
#[derive(Debug, Clone)]
#[expect(clippy::struct_excessive_bools, reason = "the options are independent")]
pub struct Manager {
    client: Client,
    observer: Observer,
    /// The server that runs the commands, if there is one only.
    pinned: Option<String>,
    address: String,
    uri: String,
    retry_reads: bool,
    retry_writes: bool,
    max_adaptive_retries: u32,
    write_concern: WriteConcern,
    read_concern: ReadConcern,
    read_preference: ReadPreference,
}

/// The commands that wait for the operation time of a session with causal
/// consistency.
const CAUSAL_READS: [&str; 4] = ["aggregate", "count", "distinct", "find"];

/// The label of an error after which a write can run once more.
const RETRYABLE_WRITE_ERROR: &str = "RetryableWriteError";

/// The sizes of a cursor's batches.
#[derive(Clone, Copy)]
struct Batches {
    size: i64,
    limit: i64,
    max_await_time_ms: Option<i64>,
    /// The operation of the next batches.
    operation: Operation,
}

/// Which method runs a command: it decides which concerns of the manager
/// the command gets, and whether it runs once more after some errors.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum CommandKind {
    /// `executeCommand()`.
    #[default]
    Raw,
    /// `executeReadCommand()`.
    Read,
    /// `executeWriteCommand()`.
    Write,
    /// `executeReadWriteCommand()`.
    ReadWrite,
}

/// Whether a command runs once more after some errors.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Retry {
    #[default]
    Never,
    /// A read, after a network error or an error of a server that changes
    /// its state.
    Read,
    /// A write of single documents, after an error with the label
    /// `RetryableWriteError`. A number makes sure that the server does it
    /// only once.
    Write,
}

/// A command that runs in a database.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of the command"
)]
struct Run<'a> {
    database: &'a str,
    command: bson::Document,
    kind: CommandKind,
    retry: Retry,
    in_transaction: bool,
    /// Whether the server's answer counts.
    acknowledged: bool,
}

impl<'a> Run<'a> {
    const fn once(database: &'a str, command: bson::Document) -> Self {
        Self {
            database,
            command,
            kind: CommandKind::Raw,
            retry: Retry::Never,
            in_transaction: false,
            acknowledged: true,
        }
    }

    fn name(&self) -> &str {
        self.command.keys().next().map_or("", String::as_str)
    }
}

/// The execute options: a session, and the concerns of the operation.
#[derive(Default)]
struct ExecuteOptions<'a> {
    session: Option<&'a Session>,
    read_preference: Option<&'a ReadPreference>,
    write_concern: Option<&'a WriteConcern>,
    read_concern: Option<&'a ReadConcern>,
    retry: Retry,
    kind: CommandKind,
}

impl<'a> ExecuteOptions<'a> {
    fn parse(options: &'a PhpArray) -> Result<Self, Thrown> {
        Ok(Self {
            session: object_option(options, "session", Session::CLASS)?,
            read_preference: object_option(options, "readPreference", ReadPreference::CLASS)?,
            write_concern: object_option(options, "writeConcern", WriteConcern::CLASS)?,
            read_concern: object_option(options, "readConcern", ReadConcern::CLASS)?,
            ..Self::default()
        })
    }

    /// Whether a write concern error is thrown. The methods that are not
    /// for writes leave it in the reply.
    const fn throws_write_concern_error(&self) -> bool {
        matches!(self.kind, CommandKind::Write | CommandKind::ReadWrite)
    }

    fn in_transaction(&self) -> bool {
        self.session.is_some_and(Session::is_in_transaction)
    }

    /// Takes the manager's read preference if there is no other. A
    /// transaction has its own.
    fn inherit_read_preference(&mut self, manager: &'a Manager) {
        if !self.in_transaction() {
            self.read_preference = self.read_preference.or(Some(&manager.read_preference));
        }
    }

    fn criteria(&self) -> Result<Option<SelectionCriteria>, Thrown> {
        let preference = self
            .read_preference
            .filter(|preference| preference.mode() != ReadPreference::PRIMARY);
        let Some(session) = self.session.filter(|session| session.is_in_transaction()) else {
            return Ok(preference.map(ReadPreference::criteria));
        };
        let refused = |code| {
            Err(Thrown::new(
                exception::RUNTIME_EXCEPTION,
                "Read preference in a transaction must be primary",
                code,
            ))
        };
        if preference.is_some() {
            return refused(16);
        }
        if matches!(self.kind, CommandKind::Raw | CommandKind::Read)
            && !session.transaction_reads_primary()
        {
            return refused(53);
        }
        Ok(None)
    }

    /// Whether the server acknowledges the command.
    fn is_acknowledged(&self) -> bool {
        self.write_concern.is_none_or(WriteConcern::is_acknowledged)
    }

    /// The checks of a write concern with a session. `inherited` is the
    /// one of the manager, which counts if there is no option.
    fn check_write_concern(&self, inherited: Option<&WriteConcern>) -> Result<(), Thrown> {
        let Some(session) = self.session else {
            return Ok(());
        };
        let concern = self.write_concern.or(inherited);
        if concern.is_some_and(|concern| !concern.is_acknowledged()) {
            return Err(exception::invalid_argument(
                "Cannot combine \"session\" option with an unacknowledged write concern",
            ));
        }
        if self.write_concern.is_some() && session.is_in_transaction() {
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
        _ => is_network_error(error),
    }
}

/// Whether an overloaded server refused the command.
fn is_overloaded(error: &Error) -> bool {
    error.contains_label("SystemOverloadedError") && error.contains_label("RetryableError")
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

/// A `username` or `password` of the URI options, which must be a string.
fn credential<'a>(name: &str, value: &'a Value) -> Result<Cow<'a, str>, Thrown> {
    let given = match value {
        Value::String(text) => return Ok(text.to_string_lossy()),
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Int(number) if i32::try_from(*number).is_ok() => "32-bit integer",
        Value::Int(_) => "64-bit integer",
        Value::Float(_) => "double",
        Value::Array(array) if array.is_list() => "array",
        _ => "document",
    };
    Err(exception::invalid_argument(format!(
        "Expected string for \"{name}\" URI option, {given} given"
    )))
}

/// The connection string with the `username` and the `password` of
/// `uri_options`, which replace its own. A password without a user name has
/// no effect.
fn with_credentials<'a>(uri: &'a str, uri_options: &PhpArray) -> Result<Cow<'a, str>, Thrown> {
    let (mut username, mut password) = (None, None);
    for (key, value) in uri_options {
        let name = String::from_utf8_lossy(&key.bytes()).into_owned();
        if name.eq_ignore_ascii_case("username") {
            username = Some(credential(&name, value)?);
        } else if name.eq_ignore_ascii_case("password") {
            password = Some(credential(&name, value)?);
        }
    }
    if username.as_deref() == Some("") {
        return Err(exception::invalid_argument(
            "Failed to parse URI options: 'default' authentication mechanism requires a username",
        ));
    }
    let (Some((scheme, rest)), true) = (
        uri.split_once("://"),
        username.is_some() || password.is_some(),
    ) else {
        return Ok(uri.into());
    };
    let authority = &rest[..rest.find(['/', '?']).unwrap_or(rest.len())];
    let own = authority.rsplit_once('@').map(|(user, _)| user);
    let hosts = own.map_or(rest, |own| &rest[own.len() + 1..]);
    let (own_username, own_password) = match own.map(|own| own.split_once(':')) {
        Some(Some((username, password))) => (Some(username), Some(password)),
        Some(None) => (own, None),
        None => (None, None),
    };
    let encode = |text: Cow<'_, str>| Cow::Owned(percent_encode(&text));
    let password = password
        .map(encode)
        .or_else(|| own_password.map(Cow::Borrowed));
    let Some(username) = username
        .map(encode)
        .or_else(|| own_username.map(Cow::Borrowed))
    else {
        return Ok(uri.into());
    };
    let password = password.map_or_else(String::new, |password| format!(":{password}"));
    Ok(format!("{scheme}://{username}{password}@{hosts}").into())
}

/// The connection string with `uri_options` added to its query: strings
/// percent-encoded, booleans as `true`/`false`; arrays are skipped, and so
/// are the credentials (see [`with_credentials`]).
fn with_uri_options(uri: &str, uri_options: &PhpArray) -> String {
    let mut query = Vec::new();
    for (key, value) in uri_options {
        let name = key.bytes();
        if name.eq_ignore_ascii_case(b"username") || name.eq_ignore_ascii_case(b"password") {
            continue;
        }
        let text = match value {
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => numeric::float_to_string(*f),
            Value::String(s) => percent_encode(&s.to_string_lossy()),
            _ => continue,
        };
        query.push(format!("{}={text}", String::from_utf8_lossy(&name)));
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

/// The connection string without `serverSelectionTryOnce`, which the Rust
/// driver does not know: it always looks for a server until the time is
/// over, as with `false`.
fn without_try_once(uri: &str) -> String {
    let Some((hosts, query)) = uri.split_once('?') else {
        return uri.to_owned();
    };
    let query: Vec<&str> = query
        .split('&')
        .filter(|option| {
            let name = option.split('=').next().unwrap_or_default();
            !name.eq_ignore_ascii_case("serverSelectionTryOnce")
        })
        .collect();
    if query.is_empty() {
        return hosts.to_owned();
    }
    format!("{hosts}?{}", query.join("&"))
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
        let with_credentials = with_credentials(uri, uri_options)?;
        let full_uri = without_try_once(&with_uri_options(&with_credentials, uri_options));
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
        let retry_writes = options.retry_writes.unwrap_or(true);
        let max_adaptive_retries = options.max_adaptive_retries.unwrap_or(2);
        // The Rust driver looks for a replica set behind a single host.
        if options.direct_connection.is_none()
            && options.hosts.len() == 1
            && options.repl_set_name.is_none()
            && options.load_balanced != Some(true)
            && !uri.starts_with("mongodb+srv://")
        {
            options.direct_connection = Some(true);
        }
        // Without background threads, libmongoc has no streaming monitor. A
        // streaming one sees the recovery of a server only at its next answer,
        // after up to 10 seconds.
        options.server_monitoring_mode = Some(ServerMonitoringMode::Poll);
        options.driver_info = driver.or(options.driver_info);
        options.server_api = server_api.map(ServerApi::to_driver);
        // libmongoc sends an empty password, which the server refuses.
        if let Some(credential) = &mut options.credential
            && credential.mechanism.is_none()
        {
            credential.password.get_or_insert_default();
        }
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
            retry_writes,
            max_adaptive_retries,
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
    #[expect(clippy::unused_self, reason = "the signature of the PHP method")]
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

    /// `getWriteConcern()`: the one of the connection string and the options.
    pub const fn write_concern(&self) -> &WriteConcern {
        &self.write_concern
    }

    /// `getReadConcern()`: the one of the connection string and the options.
    pub const fn read_concern(&self) -> &ReadConcern {
        &self.read_concern
    }

    /// `getReadPreference()`: the one of the connection string and the options.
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

    /// Whether the manager is of a server (`Server::manager()`) that is a
    /// secondary.
    pub fn is_secondary(&self) -> Result<bool, Thrown> {
        let Some(address) = &self.pinned else {
            return Ok(false);
        };
        Ok(self.observer.servers()?.iter().any(|server| {
            server.address == *address && server.server_type == ServerType::RsSecondary
        }))
    }

    /// `startSession($options)`: a session for causally consistent reads and
    /// for transactions, with the read and write settings of this manager.
    pub fn start_session(&self, options: &PhpArray) -> Result<Session, Thrown> {
        let mut inherited = php_array!["readPreference" => self.read_preference.clone().object()];
        if !self.read_concern.is_default() {
            inherited.insert("readConcern", self.read_concern.clone().object());
        }
        if !self.write_concern.is_default() {
            inherited.insert("writeConcern", self.write_concern.clone().object());
        }
        Session::start(&self.client, self.observer.clone(), inherited, options)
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
        match &self.pinned {
            // The driver sends no read preference with a pinned server.
            Some(address) if !self.observer.is_single() => Some(at_address(address)),
            _ => criteria,
        }
    }

    /// Runs `command` in no session of the caller.
    pub(crate) fn run_plain(
        &self,
        database: &str,
        command: bson::Document,
        criteria: Option<SelectionCriteria>,
    ) -> Result<bson::Document, Thrown> {
        self.run_with_retry(Run::once(database, command), criteria, None)
    }

    /// Runs `command` in `session`.
    pub(crate) fn run_in_session(
        &self,
        database: &str,
        command: bson::Document,
        criteria: Option<SelectionCriteria>,
        session: &mut ClientSession,
    ) -> Result<bson::Document, Thrown> {
        self.run_with_retry(Run::once(database, command), criteria, Some(session))
    }

    /// Runs a command, in `session` if there is one, and once more as its `retry` tells.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "each call makes its criteria"
    )]
    fn run_with_retry(
        &self,
        mut run: Run<'_>,
        criteria: Option<SelectionCriteria>,
        mut session: Option<&mut ClientSession>,
    ) -> Result<bson::Document, Thrown> {
        if run.retry == Retry::Write
            && let Some(session) = session.as_deref_mut()
        {
            match self.observer.next_transaction_number(session)? {
                Some(number) => {
                    run.command.insert("txnNumber", number);
                }
                None => run.retry = Retry::Never,
            }
        }
        let database = run.database;
        self.repeat(&run, |command| {
            let result = self
                .client
                .database(database)
                .run_command(command)
                .optional(self.criteria(criteria.clone()), |action, criteria| {
                    action.selection_criteria(criteria)
                })
                .optional(session.as_deref_mut(), |action, session| {
                    action.session(session)
                })
                .run();
            if let (Err(error), Some(session)) = (&result, session.as_deref()) {
                self.observer.note_error(session, error);
            }
            result
        })
    }

    /// Sends a command with `send`, once more as its `retry` tells, and
    /// calls the subscribers.
    fn repeat(
        &self,
        run: &Run<'_>,
        mut send: impl FnMut(bson::Document) -> Result<bson::Document, Error>,
    ) -> Result<bson::Document, Thrown> {
        self.observer.observe(|delivery| {
            if !run.acknowledged {
                delivery.ignore_replies();
                return match send(run.command.clone()) {
                    Err(error) if error.server_response().is_none() => {
                        Err(from_command_error(&error, run.name(), run.database))
                    }
                    _ => Ok(unacknowledged_reply()),
                };
            }
            let first = self.send_overloaded(run, delivery, &mut send);
            let again = match (&first, run.retry) {
                (Err(error), Retry::Read) => is_retryable_read(error),
                (Err(error), Retry::Write) => {
                    error.contains_label(RETRYABLE_WRITE_ERROR) || is_network_error(error)
                }
                (Ok(reply), Retry::Write) => reply_labels(reply)
                    .iter()
                    .any(|label| label == RETRYABLE_WRITE_ERROR),
                _ => false,
            };
            let result = if again {
                delivery.now();
                match self.send_overloaded(run, delivery, &mut send) {
                    // The first error says more.
                    Err(error)
                        if error.contains_label("NoWritesPerformed")
                            || matches!(&*error.kind, ErrorKind::ServerSelection { .. }) =>
                    {
                        first
                    }
                    second => second,
                }
            } else {
                first
            };
            result.map_err(|error| {
                let thrown = from_command_error(&error, run.name(), run.database);
                if run.retry == Retry::Write && is_network_error(&error) {
                    let labels = error.labels().iter().cloned();
                    with_labels(thrown, labels.chain([RETRYABLE_WRITE_ERROR.to_owned()]))
                } else {
                    thrown
                }
            })
        })
    }

    /// Sends a command again while the server is overloaded.
    ///
    /// The Rust driver does that itself if both `retryReads` and
    /// `retryWrites` are on. libmongoc asks only for the one of the
    /// command.
    fn send_overloaded(
        &self,
        run: &Run<'_>,
        delivery: &Delivery<'_>,
        send: &mut impl FnMut(bson::Document) -> Result<bson::Document, Error>,
    ) -> Result<bson::Document, Error> {
        let retries = match run.kind {
            CommandKind::Raw => 0,
            // A new command would not start the transaction again.
            _ if run.in_transaction => 0,
            _ if self.retry_reads == self.retry_writes => 0,
            CommandKind::Read if !self.retry_reads => 0,
            CommandKind::Write | CommandKind::ReadWrite if !self.retry_writes => 0,
            _ => self.max_adaptive_retries,
        };
        for attempt in 1..=retries {
            match send(run.command.clone()) {
                Err(error) if is_overloaded(&error) => {
                    delivery.now();
                    thread::sleep(overload_backoff(attempt));
                }
                result => return result,
            }
        }
        send(run.command.clone())
    }

    /// How a command runs once more.
    fn retry_of(&self, command: &bson::Document, options: &ExecuteOptions<'_>) -> Retry {
        let name = command.keys().next().map_or("", String::as_str);
        match options.kind {
            _ if options.in_transaction() => Retry::Never,
            CommandKind::Read if self.retry_reads => Retry::Read,
            CommandKind::Write | CommandKind::ReadWrite
                if name.eq_ignore_ascii_case("findAndModify") =>
            {
                self.retry_of_write(options)
            }
            _ => Retry::Never,
        }
    }

    /// How a write of single documents runs once more.
    fn retry_of_write(&self, options: &ExecuteOptions<'_>) -> Retry {
        let concern = options.write_concern.unwrap_or(&self.write_concern);
        if self.retry_writes && concern.is_acknowledged() && !options.in_transaction() {
            Retry::Write
        } else {
            Retry::Never
        }
    }

    /// A session for one operation.
    fn implicit_session(&self) -> Result<ClientSession, Thrown> {
        self.client
            .start_session()
            .causal_consistency(false)
            .run()
            .map_err(|error| from_driver_error(&error))
    }

    /// Runs `command` on `database`, in the session if one is given.
    fn run(
        &self,
        database: &str,
        command: bson::Document,
        options: &ExecuteOptions<'_>,
    ) -> Result<bson::Document, Thrown> {
        let criteria = options.criteria()?;
        let run = Run {
            database,
            command,
            kind: options.kind,
            retry: options.retry,
            in_transaction: options.in_transaction(),
            acknowledged: options.is_acknowledged(),
        };
        let Some(session) = options.session else {
            if run.retry != Retry::Write {
                return self.run_with_retry(run, criteria, None);
            }
            let mut session = self.implicit_session()?;
            return self.run_with_retry(run, criteria, Some(&mut session));
        };
        let reply = session.with(|session| self.run_with_retry(run, criteria, Some(session)))?;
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
        if options.throws_write_concern_error() {
            check_write_concern_error(&reply)?;
        }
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
        let run = Run {
            database,
            command,
            kind: options.kind,
            retry: options.retry,
            in_transaction: options.in_transaction(),
            acknowledged: options.is_acknowledged(),
        };
        let (reply, session, address) =
            if let (Some(session), Some(object)) = (options.session, session_object) {
                let (reply, address) = session.with(|session| {
                    self.observer.watch_session(session.id())?;
                    let reply = self.run_with_retry(run, criteria, Some(session));
                    Ok((reply?, self.observer.session_address(session.id())?))
                })?;
                session.record_reply(&reply);
                (reply, CursorSession::Given(object), address)
            } else {
                let mut session = self.implicit_session()?;
                self.observer.watch_session(session.id())?;
                let reply = self.run_with_retry(run, criteria, Some(&mut session));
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
            operation: batches.operation,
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
        self.execute(CommandKind::Raw, database, command, options)
    }

    /// `executeReadCommand($db, $command, $options)`: with the manager's
    /// read preference and read concern where `options` has none. It runs
    /// once more after some errors (`retryReads`).
    pub fn execute_read_command(
        &self,
        database: &str,
        command: &Command,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        self.execute(CommandKind::Read, database, command, options)
    }

    /// `executeWriteCommand($db, $command, $options)`: with the manager's
    /// write concern where `options` has none. `findAndModify` runs once
    /// more after some errors (`retryWrites`).
    pub fn execute_write_command(
        &self,
        database: &str,
        command: &Command,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        self.execute(CommandKind::Write, database, command, options)
    }

    /// `executeReadWriteCommand($db, $command, $options)`: with the
    /// manager's read concern and write concern where `options` has none.
    pub fn execute_read_write_command(
        &self,
        database: &str,
        command: &Command,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        self.execute(CommandKind::ReadWrite, database, command, options)
    }

    fn execute(
        &self,
        kind: CommandKind,
        database: &str,
        command: &Command,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        let mut parsed = ExecuteOptions::parse(options)?;
        parsed.kind = kind;
        match kind {
            CommandKind::Read => {
                parsed.write_concern = None;
                parsed.inherit_read_preference(self);
            }
            CommandKind::Write => {
                parsed.read_concern = None;
                parsed.read_preference = None;
            }
            CommandKind::ReadWrite => parsed.read_preference = None,
            CommandKind::Raw => {}
        }
        let is_write = matches!(kind, CommandKind::Write | CommandKind::ReadWrite);
        parsed.check_write_concern(is_write.then_some(&self.write_concern))?;
        if !parsed.in_transaction() {
            if matches!(kind, CommandKind::Read | CommandKind::ReadWrite) {
                parsed.read_concern = parsed.read_concern.or(Some(&self.read_concern));
            }
            if is_write {
                parsed.write_concern = parsed
                    .write_concern
                    .or_else(|| Some(&self.write_concern).filter(|concern| !concern.is_default()));
            }
        }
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
        parsed.retry = self.retry_of(&document, &parsed);
        let name = document.keys().next().cloned().unwrap_or_default();
        if CURSOR_COMMANDS.contains(&name.as_str()) {
            let batches = Batches {
                size: document
                    .get_document("cursor")
                    .map_or(0, |cursor| reply_int(cursor, "batchSize")),
                limit: 0,
                max_await_time_ms: command.max_await_time_ms(),
                operation: Operation::NONE,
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
        if parsed.throws_write_concern_error() {
            check_write_concern_error(&reply)?;
        }
        let server = self
            .observer
            .last_address()?
            .map(|address| self.known_server(address))
            .transpose()?;
        Ok(Cursor::new(vec![reply], 0, None, server))
    }

    /// `executeQuery($namespace, $query, $options)`: runs a query on
    /// `namespace`, which is `database.collection`.
    pub fn execute_query(
        &self,
        namespace: &str,
        query: &Query,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        let (database, collection) = split_namespace(namespace)?;
        let mut parsed = ExecuteOptions::parse(options)?;
        parsed.inherit_read_preference(self);
        let mut command = query.command(collection);
        if !self.read_concern.is_default()
            && !parsed.in_transaction()
            && !command.contains_key("readConcern")
        {
            command.insert("readConcern", self.read_concern.to_document());
        }
        parsed.kind = CommandKind::Read;
        parsed.retry = self.retry_of(&command, &parsed);
        Self::add_cluster_time(&mut command, &parsed);
        let operation = Operation::next();
        let batches = Batches {
            size: query.batch_size(),
            limit: query.limit(),
            max_await_time_ms: query.max_await_time_ms(),
            operation,
        };
        let session = session_object(options);
        let cursor =
            operation.run(|| self.run_cursor(database, command, batches, &parsed, session))?;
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
        let mut parsed = ExecuteOptions::parse(options)?;
        parsed.check_write_concern(Some(&self.write_concern))?;
        let in_transaction = parsed.in_transaction();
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
        parsed.write_concern = (!in_transaction).then_some(write_concern);
        parsed.kind = CommandKind::Write;
        let mut result = WriteResult {
            acknowledged,
            write_concern: write_concern.clone(),
            ..WriteResult::default()
        };
        let mut start = 0;
        let mut message = Message::default();
        let mut refused = None;
        while start < bulk.writes.len() {
            let kind = bulk.writes[start].kind();
            if start == message.end {
                message = message.next(&bulk.writes);
                if let Some(thrown) = message.too_large(&bulk.writes) {
                    refused = Some(thrown);
                    if bulk.ordered {
                        break;
                    }
                    message.skip_kind(&bulk.writes);
                    start = message.end;
                    continue;
                }
            }
            let end = batch_end(&bulk.writes[..message.end], start);
            let mut command = bulk_command(collection, bulk, start..end);
            if !write_concern.is_default() && !in_transaction {
                command.insert("writeConcern", write_concern.to_document());
            }
            parsed.retry = if bulk.writes[start..end].iter().any(Write::is_multi) {
                Retry::Never
            } else {
                self.retry_of_write(&parsed)
            };
            let run = Operation::NONE.run(|| self.run(database, command, &parsed));
            let reply = match run {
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
            // The extension loses the text of the error when it sends the next
            // message.
            if let Some(thrown) = &mut refused {
                *thrown = exception::runtime("");
            }
            start = end;
        }
        if let Some(address) = self.observer.last_address()? {
            result.server = Some(self.known_server(address)?);
        }
        if !result.write_errors.is_empty() || result.write_concern_error.is_some() {
            return Err(bulk_write_exception(result));
        }
        if let Some(thrown) = refused {
            return Err(command_failed(thrown, result));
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
        let mut parsed = ExecuteOptions::parse(options)?;
        let in_transaction = parsed.in_transaction();
        if in_transaction && parsed.write_concern.is_some() {
            return Err(Thrown::new(
                exception::INVALID_ARGUMENT_EXCEPTION,
                "Cannot set write concern after starting a transaction.",
                22,
            ));
        }
        parsed.check_write_concern(Some(&self.write_concern))?;
        let write_concern = parsed.write_concern.unwrap_or(&self.write_concern);
        parsed.write_concern = (!in_transaction).then_some(write_concern);
        parsed.kind = CommandKind::Write;
        let batches = bulk.start(write_concern.is_acknowledged())?;
        let mut outcome = Outcome::new(bulk, write_concern.is_acknowledged())?;
        let operation = Operation::next();
        for batch in batches {
            let batch = match batch {
                Ok(batch) => batch,
                Err(thrown) => return Err(outcome.failed(thrown)),
            };
            let mut command = batch.command;
            parsed.retry = if is_multi_command(&command) {
                Retry::Never
            } else {
                self.retry_of_write(&parsed)
            };
            if !write_concern.is_default() && !in_transaction {
                command.insert("writeConcern", write_concern.to_document());
            }
            let no_limits = Batches {
                size: 0,
                limit: 0,
                max_await_time_ms: None,
                operation: Operation::NONE,
            };
            let session = session_object(options);
            let run =
                operation.run(|| self.open_cursor("admin", command, no_limits, &parsed, session));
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

/// How long to wait before the retry number `attempt` of a command that an
/// overloaded server refused.
fn overload_backoff(attempt: u32) -> Duration {
    const LARGEST: i64 = 1 << 32;
    #[expect(clippy::cast_precision_loss, reason = "at most 2^32")]
    let jitter = random_int(0, LARGEST).unwrap_or(LARGEST) as f64 / LARGEST as f64;
    let longest = Duration::from_millis(100)
        .saturating_mul(2_u32.saturating_pow(attempt))
        .min(Duration::from_secs(10));
    longest.mul_f64(jitter)
}

/// The command of the `writes` of `bulk`, which are of one kind.
fn bulk_command(collection: &str, bulk: &BulkWrite, writes: Range<usize>) -> bson::Document {
    let kind = bulk.writes[writes.start].kind();
    let statements: Vec<Bson> = bulk.writes[writes]
        .iter()
        .map(|write| Bson::Document(write.document().clone()))
        .collect();
    let field = match kind {
        "insert" => "documents",
        "update" => "updates",
        _ => "deletes",
    };
    let mut command = bson::doc! { kind: collection, field: statements, "ordered": bulk.ordered };
    if let Some(bypass) = bulk.bypass_document_validation.filter(|_| kind != "delete") {
        command.insert("bypassDocumentValidation", bypass);
    }
    if let Some(comment) = &bulk.comment {
        command.insert("comment", comment.clone());
    }
    if let Some(let_) = bulk.let_.as_ref().filter(|_| kind != "insert") {
        command.insert("let", let_.clone());
    }
    command
}

/// The writes that the extension sends in one message. A write that is too
/// large stops its whole message.
#[derive(Debug, Clone, Copy, Default)]
struct Message {
    /// The first of the writes of one kind.
    first_of_kind: usize,
    start: usize,
    end: usize,
}

impl Message {
    /// The next message of `writes`, which has a write at least.
    fn next(self, writes: &[Write]) -> Self {
        let start = self.end;
        let kind = writes[start].kind();
        let same_kind = start > 0 && writes[start - 1].kind() == kind;
        let mut bytes = 0_usize;
        let count = writes[start..]
            .iter()
            .take(MAX_WRITE_BATCH)
            .take_while(|write| {
                let size = write.size();
                bytes = bytes.saturating_add(size);
                write.kind() == kind && (bytes <= MAX_MESSAGE || size > LARGEST_WRITE)
            })
            .count();
        Self {
            first_of_kind: if same_kind { self.first_of_kind } else { start },
            start,
            end: start + count.max(1),
        }
    }

    /// Leaves out the other writes of the same kind.
    fn skip_kind(&mut self, writes: &[Write]) {
        let kind = writes[self.start].kind();
        self.end += writes[self.end..]
            .iter()
            .take_while(|write| write.kind() == kind)
            .count();
    }

    /// The error of a write that no server takes. Its text is lost when a
    /// message of the same writes went before.
    fn too_large(self, writes: &[Write]) -> Option<Thrown> {
        let size = writes[self.start..self.end]
            .iter()
            .map(Write::size)
            .find(|size| *size > LARGEST_WRITE)?;
        if self.start != self.first_of_kind {
            return Some(exception::runtime(""));
        }
        Some(Thrown::new(
            exception::RUNTIME_EXCEPTION,
            format!(
                "Document {} is too large for the cluster. Document is {size} bytes, max is {MAX_DOCUMENT}.",
                self.start
            ),
            BSON_INVALID,
        ))
    }
}

/// The end of the write command that starts at `start`: writes of one
/// kind, in the limits of a command.
fn batch_end(writes: &[Write], start: usize) -> usize {
    let kind = writes[start].kind();
    // For the other fields of the command.
    let mut bytes = 1000_usize;
    writes[start..]
        .iter()
        .take(MAX_WRITE_BATCH)
        .enumerate()
        .take_while(|(index, write)| {
            bytes = bytes.saturating_add(write.size() + element_overhead(*index));
            write.kind() == kind && (*index == 0 || bytes <= MAX_COMMAND)
        })
        .last()
        .map_or(start + 1, |(index, _)| start + index + 1)
}

/// Whether a `bulkWrite` command has an operation on many documents.
fn is_multi_command(command: &bson::Document) -> bool {
    command.get_array("ops").is_ok_and(|operations| {
        operations
            .iter()
            .filter_map(Bson::as_document)
            .any(|operation| operation.get_bool("multi").unwrap_or(false))
    })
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
fn command_failed(thrown: Thrown, mut result: WriteResult) -> Thrown {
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
    result
        .error_replies
        .extend(thrown.property("resultDocument").cloned());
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
            0,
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
#[expect(clippy::struct_field_names, reason = "the name in PHP and in MongoDB")]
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
