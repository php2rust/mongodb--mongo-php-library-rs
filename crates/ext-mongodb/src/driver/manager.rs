//! `MongoDB\Driver\Manager` and `MongoDB\Driver\Server`.
//!
//! Upstream: none

use std::time::Duration;

use mongodb::bson::{self, Bson};
use mongodb::options::{
    Acknowledgment, ClientOptions, ReadConcernLevel, ReadPreference as DriverReadPreference,
    SelectionCriteria,
};
use mongodb::sync::Client;
use php_value::{Key, Object, PhpArray, PhpObject, Thrown, Value, numeric};

use super::bulk_write::Write;
use super::command::object_option;
use super::cursor::Source;
use super::error::from_driver_error;
use super::{
    BulkWrite, Command, Cursor, Query, ReadConcern, ReadPreference, Session, WValue, WriteConcern,
    WriteConcernError, WriteError, WriteResult,
};
use crate::bson::{TypeMap, to_php, to_php_value};
use crate::exception;

/// The commands whose reply is a cursor, which `executeCommand()`
/// iterates.
const CURSOR_COMMANDS: [&str; 5] = [
    "aggregate",
    "find",
    "listCollections",
    "listIndexes",
    "listSearchIndexes",
];

/// `MongoDB\Driver\Manager`: a connection pool for a connection string.
///
/// Servers are selected when an operation runs, as with libmongoc, so a
/// server that cannot be reached fails the first operation.
#[derive(Debug, Clone)]
pub struct Manager {
    client: Client,
    address: String,
    uri: String,
    write_concern: WriteConcern,
    read_concern: ReadConcern,
    read_preference: ReadPreference,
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

    fn criteria(&self) -> Option<SelectionCriteria> {
        self.read_preference
            .filter(|preference| preference.mode() != ReadPreference::PRIMARY)
            .map(ReadPreference::criteria)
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

impl Manager {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Manager";

    /// `new Manager($uri, $uriOptions)`: the connection is made when an
    /// operation runs. The URI options are added to the connection
    /// string's query (an option there is overridden).
    pub fn new(uri: Option<&str>, uri_options: &PhpArray) -> Result<Self, Thrown> {
        let uri = uri.unwrap_or("mongodb://127.0.0.1/");
        if !uri.starts_with("mongodb://") && !uri.starts_with("mongodb+srv://") {
            return Err(exception::invalid_argument(
                "Failed to parse MongoDB URI: Invalid URI scheme. Expected one of \"mongodb://\" or \"mongodb+srv://\".",
            ));
        }
        let full_uri = with_uri_options(uri, uri_options);
        let options = ClientOptions::parse(full_uri.as_str())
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
        let address = options.hosts.first().map_or_default(ToString::to_string);
        let read_preference = match &options.selection_criteria {
            Some(SelectionCriteria::ReadPreference(preference)) => {
                ReadPreference::new(match preference {
                    DriverReadPreference::PrimaryPreferred { .. } => {
                        ReadPreference::PRIMARY_PREFERRED
                    }
                    DriverReadPreference::Secondary { .. } => ReadPreference::SECONDARY,
                    DriverReadPreference::SecondaryPreferred { .. } => {
                        ReadPreference::SECONDARY_PREFERRED
                    }
                    DriverReadPreference::Nearest { .. } => ReadPreference::NEAREST,
                    // Primary, and modes added later.
                    _ => ReadPreference::PRIMARY,
                })?
            }
            _ => ReadPreference::default(),
        };
        let client = Client::with_options(options).map_err(|error| from_driver_error(&error))?;
        Ok(Self {
            client,
            address,
            uri: uri.to_owned(),
            write_concern,
            read_concern,
            read_preference,
        })
    }

    /// The driver's client.
    pub const fn client(&self) -> &Client {
        &self.client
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

    /// `startSession($options)`.
    pub fn start_session(&self) -> Result<Session, Thrown> {
        self.client
            .start_session()
            .run()
            .map(Session::new)
            .map_err(|error| from_driver_error(&error))
    }

    /// `selectServer()`: the server the operations of a read preference
    /// use, checking the connection with a `ping`.
    pub fn select_server(&self) -> Result<Server, Thrown> {
        let reply = self
            .client
            .database("admin")
            .run_command(bson::doc! { "hello": 1 })
            .run()
            .map_err(|error| from_driver_error(&error))?;
        Ok(Server {
            address: self.address.clone(),
            info: reply,
        })
    }

    /// Runs `command` on `database`, in the session if one is given.
    fn run(
        &self,
        database: &str,
        command: bson::Document,
        options: &ExecuteOptions<'_>,
    ) -> Result<bson::Document, Thrown> {
        let db = self.client.database(database);
        let criteria = options.criteria();
        let action = db
            .run_command(command)
            .optional(criteria, |action, criteria| {
                action.selection_criteria(criteria)
            });
        match options.session {
            Some(session) => session.with(|session| {
                action
                    .session(session)
                    .run()
                    .map_err(|error| from_driver_error(&error))
            }),
            None => action.run().map_err(|error| from_driver_error(&error)),
        }
    }

    /// Runs a command whose reply is a cursor.
    fn run_cursor(
        &self,
        database: &str,
        command: bson::Document,
        batch_size: Option<u32>,
        max_await_time_ms: Option<i64>,
        options: &ExecuteOptions<'_>,
        session_object: Option<Object>,
    ) -> Result<Cursor, Thrown> {
        let db = self.client.database(database);
        let comment = command.get("comment").cloned();
        let mut action = db.run_cursor_command(command);
        if let Some(criteria) = options.criteria() {
            action = action.selection_criteria(criteria);
        }
        if let Some(size) = batch_size {
            action = action.batch_size(size);
        }
        if let Some(ms) = max_await_time_ms.and_then(|ms| u64::try_from(ms).ok()) {
            action = action.max_time(Duration::from_millis(ms));
        }
        if let Some(comment) = comment {
            action = action.comment(comment);
        }
        if let (Some(session), Some(object)) = (options.session, session_object) {
            let cursor = session.with(|session| {
                action
                    .session(session)
                    .run()
                    .map_err(|error| from_driver_error(&error))
            })?;
            Ok(Cursor::new(Source::Session(cursor, object), 0))
        } else {
            let cursor = action.run().map_err(|error| from_driver_error(&error))?;
            Ok(Cursor::new(Source::Driver(cursor), 0))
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
        let mut document = command.document().clone();
        if let Some(concern) = parsed.write_concern {
            document.insert("writeConcern", concern.to_document());
        }
        if let Some(concern) = parsed.read_concern.filter(|concern| !concern.is_default()) {
            document.insert("readConcern", concern.to_document());
        }
        let name = document.keys().next().cloned().unwrap_or_default();
        let explain = document.contains_key("explain");
        if CURSOR_COMMANDS.contains(&name.as_str()) && !explain {
            let batch_size = document
                .get_document("cursor")
                .ok()
                .and_then(|cursor| u32::try_from(reply_int(cursor, "batchSize")).ok())
                .filter(|size| *size > 0);
            return self.run_cursor(
                database,
                document,
                batch_size,
                command.max_await_time_ms(),
                &parsed,
                session_object(options),
            );
        }
        let reply = self.run(database, document, &parsed)?;
        Ok(Cursor::from_documents(vec![reply]))
    }

    /// `executeReadCommand()`, `executeWriteCommand()` and
    /// `executeReadWriteCommand()` run as `executeCommand()`.
    pub fn execute_query(
        &self,
        namespace: &str,
        query: &Query,
        options: &PhpArray,
    ) -> Result<Cursor, Thrown> {
        let (database, collection) = split_namespace(namespace)?;
        let parsed = ExecuteOptions::parse(options)?;
        self.run_cursor(
            database,
            query.command(collection),
            query.batch_size(),
            query.max_await_time_ms(),
            &parsed,
            session_object(options),
        )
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
        let write_concern = parsed.write_concern.unwrap_or(&self.write_concern);
        let mut result = WriteResult {
            acknowledged: write_concern.is_acknowledged(),
            ..WriteResult::default()
        };
        let mut start = 0;
        while start < bulk.writes.len() {
            let kind = bulk.writes[start].kind();
            let end = bulk.writes[start..]
                .iter()
                .position(|write| write.kind() != kind)
                .map_or(bulk.writes.len(), |length| start + length);
            let statements: Vec<Bson> = bulk.writes[start..end]
                .iter()
                .map(|write| match write {
                    Write::Insert(document) | Write::Update(document) | Write::Delete(document) => {
                        Bson::Document(document.clone())
                    }
                })
                .collect();
            let field = match kind {
                "insert" => "documents",
                "update" => "updates",
                _ => "deletes",
            };
            let mut command =
                bson::doc! { kind: collection, field: statements, "ordered": bulk.ordered };
            if !write_concern.is_default() {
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
            let reply = self.run(database, command, &parsed)?;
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
        if !result.write_errors.is_empty() || result.write_concern_error.is_some() {
            return Err(bulk_write_exception(result));
        }
        Ok(result)
    }

    /// The manager as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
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
                format!(
                    "Write Concern error: {}",
                    error.map_or("", |error| error.message.as_str())
                ),
                error.map_or(0, |error| error.code),
            )
        }
        errors => (
            format!(
                "Multiple write errors: {}",
                errors
                    .iter()
                    .map(|error| format!("\"{}\"", error.message))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            0,
        ),
    };
    Thrown::new(exception::BULK_WRITE_EXCEPTION, message, code)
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
            _ => return None,
        }))
    }
}

/// `MongoDB\Driver\Server`: a server of the topology, as `selectServer()`
/// found it.
#[derive(Debug, Clone)]
pub struct Server {
    address: String,
    info: bson::Document,
}

impl Server {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Server";
    /// `Server::TYPE_STANDALONE`.
    pub const TYPE_STANDALONE: i64 = 1;
    /// `Server::TYPE_RS_PRIMARY`.
    pub const TYPE_RS_PRIMARY: i64 = 4;
    /// `Server::TYPE_MONGOS`.
    pub const TYPE_MONGOS: i64 = 2;

    /// `getHost()`.
    pub fn host(&self) -> &str {
        self.address
            .rsplit_once(':')
            .map_or(self.address.as_str(), |(host, _)| host)
    }

    /// `getPort()`.
    pub fn port(&self) -> i64 {
        self.address
            .rsplit_once(':')
            .and_then(|(_, port)| port.parse().ok())
            .unwrap_or(27017)
    }

    /// `getType()`.
    pub fn server_type(&self) -> i64 {
        if self.info.get_str("msg").ok() == Some("isdbgrid") {
            Self::TYPE_MONGOS
        } else if self.info.contains_key("setName") {
            Self::TYPE_RS_PRIMARY
        } else {
            Self::TYPE_STANDALONE
        }
    }

    /// `getInfo()`: the server's `hello` reply.
    pub fn info(&self) -> Result<Value, Thrown> {
        to_php(&self.info, &TypeMap::all_arrays())
    }

    /// `getMaxWireVersion`: the newest wire protocol the server speaks.
    pub fn max_wire_version(&self) -> i64 {
        reply_int(&self.info, "maxWireVersion")
    }
}

impl PhpObject for Server {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("host", Value::from(self.host())),
            ("port", Value::Int(self.port())),
            ("type", Value::Int(self.server_type())),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(match name.to_ascii_lowercase().as_str() {
            "gethost" => Ok(Value::from(self.host())),
            "getport" => Ok(Value::Int(self.port())),
            "gettype" => Ok(Value::Int(self.server_type())),
            "getinfo" => self.info(),
            _ => return None,
        })
    }
}
