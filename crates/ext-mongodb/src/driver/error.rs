//! The extension's exceptions for the Rust driver's errors.
//!
//! Upstream: none

use std::io;

use mongodb::bson;
use mongodb::error::{CommandError, Error, ErrorKind, WriteFailure};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use crate::bson::{TypeMap, to_php};
use crate::exception;

/// The server's error code for an operation that ran out of time
/// (`MaxTimeMSExpired`), which the extension throws as an
/// `ExecutionTimeoutException`.
const MAX_TIME_MS_EXPIRED: i32 = 50;

/// The property of an exception that `hasErrorLabel()` reads.
const ERROR_LABELS: &str = "errorLabels";

/// `RuntimeException::hasErrorLabel($errorLabel)`.
pub fn has_error_label(thrown: &Thrown, label: &str) -> bool {
    matches!(
        thrown.property(ERROR_LABELS),
        Some(Value::Array(labels))
            if labels.values().any(|known| matches!(known, Value::String(known) if *known == *label))
    )
}

/// `thrown` with its error labels, if there are any.
pub fn with_labels(thrown: Thrown, labels: impl IntoIterator<Item = String>) -> Thrown {
    let mut labels: Vec<String> = labels.into_iter().collect();
    if labels.is_empty() {
        return thrown;
    }
    labels.sort_unstable();
    labels.dedup();
    let labels = PhpArray::list(labels.into_iter().map(Value::from));
    thrown.with_property(ERROR_LABELS, Value::Array(labels))
}

/// The server's reply to a failed command, as `getResultDocument()` gives
/// it.
fn result_document(error: &Error, command: &CommandError) -> Value {
    reply_document(error).unwrap_or_else(|| {
        StdClass::object(PhpArray::from_iter([
            ("ok", Value::Float(0.0)),
            ("errmsg", Value::from(command.message.as_str())),
            ("code", Value::Int(i64::from(command.code))),
            ("codeName", Value::from(command.code_name.as_str())),
        ]))
    })
}

/// The server's reply that `error` comes from.
fn reply_document(error: &Error) -> Option<Value> {
    let reply = bson::Document::try_from(error.server_response()?.clone()).ok()?;
    to_php(&reply, &TypeMap::default()).ok()
}

/// Whether the connection failed.
pub fn is_network_error(error: &Error) -> bool {
    matches!(
        &*error.kind,
        ErrorKind::Io(_) | ErrorKind::ConnectionPoolCleared { .. }
    )
}

/// What failed on the connection: a closed one in the words of libmongoc.
fn network_message(error: &Error) -> String {
    match &*error.kind {
        ErrorKind::Io(io) if io.kind() == io::ErrorKind::UnexpectedEof => {
            "Failed to read 4 bytes: socket error or timeout".to_owned()
        }
        ErrorKind::Io(io) => io.to_string(),
        ErrorKind::ConnectionPoolCleared { message, .. } => message.clone(),
        _ => error.to_string(),
    }
}

/// The exception for the `error` of the command `name` on `database`: the
/// message of a network error names them.
pub fn from_command_error(error: &Error, name: &str, database: &str) -> Thrown {
    let thrown = from_driver_error(error);
    if !is_network_error(error) {
        return thrown;
    }
    let message = format!(
        "Failed to send \"{name}\" command with database \"{database}\": {}",
        thrown.message.to_string_lossy()
    );
    with_labels(
        Thrown::new(&thrown.class, message, thrown.code),
        error.labels().iter().cloned(),
    )
}

/// The exception the extension throws for the driver's `error`.
///
/// A server error is a `CommandException` with the server's code, message
/// and reply (`getResultDocument()`); server selection failing is a
/// `ConnectionTimeoutException` with libmongoc's code 13053, and a network
/// error one with code 4; an authentication failure an
/// `AuthenticationException`. Each has the error labels of `error`.
pub fn from_driver_error(error: &Error) -> Thrown {
    let thrown = match &*error.kind {
        ErrorKind::Command(command) if command.code == MAX_TIME_MS_EXPIRED => Thrown::new(
            exception::EXECUTION_TIMEOUT_EXCEPTION,
            command.message.as_str(),
            i64::from(command.code),
        )
        .with_property("resultDocument", result_document(error, command)),
        ErrorKind::Command(command) => exception::command(
            command.message.as_str(),
            i64::from(command.code),
            result_document(error, command),
        ),
        // Of a transaction: the driver reads the replies of other commands
        // only for errors.
        ErrorKind::Write(WriteFailure::WriteConcernError(concern)) => exception::command(
            format!("Write Concern error: {}", concern.message),
            i64::from(concern.code),
            reply_document(error).unwrap_or_default(),
        ),
        ErrorKind::ServerSelection { message, .. } => Thrown::new(
            exception::CONNECTION_TIMEOUT_EXCEPTION,
            format!("No suitable servers found: {message}"),
            13053,
        ),
        ErrorKind::Authentication { message, .. } => {
            // The driver puts "SCRAM failure: " before the server's message.
            let message = message
                .split_once(" failure: ")
                .map_or(message.as_str(), |(_, message)| message);
            Thrown::new(exception::AUTHENTICATION_EXCEPTION, message, 11)
        }
        _ if is_network_error(error) => Thrown::new(
            exception::CONNECTION_TIMEOUT_EXCEPTION,
            network_message(error),
            4,
        ),
        ErrorKind::InvalidArgument { message, .. } => exception::invalid_argument(message.as_str()),
        ErrorKind::Transaction { message, .. } => {
            Thrown::new(exception::RUNTIME_EXCEPTION, message.as_str(), 53)
        }
        _ => exception::runtime(error.to_string()),
    };
    with_labels(thrown, error.labels().iter().cloned())
}
