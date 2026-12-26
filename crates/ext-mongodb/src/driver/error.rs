//! The extension's exceptions for the Rust driver's errors.
//!
//! Upstream: none

use mongodb::bson;
use mongodb::error::{CommandError, Error, ErrorKind};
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
    error
        .server_response()
        .and_then(|reply| bson::Document::try_from(reply.clone()).ok())
        .and_then(|reply| to_php(&reply, &TypeMap::default()).ok())
        .unwrap_or_else(|| {
            StdClass::object(PhpArray::from_iter([
                ("ok", Value::Float(0.0)),
                ("errmsg", Value::from(command.message.as_str())),
                ("code", Value::Int(i64::from(command.code))),
                ("codeName", Value::from(command.code_name.as_str())),
            ]))
        })
}

/// The exception the extension throws for the driver's `error`.
///
/// A server error is a `CommandException` with the server's code, message
/// and reply (`getResultDocument()`); server selection failing is a
/// `ConnectionTimeoutException` with libmongoc's code 13053; a network
/// error a `ConnectionException`; an authentication failure an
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
        ErrorKind::ServerSelection { message, .. } => Thrown::new(
            exception::CONNECTION_TIMEOUT_EXCEPTION,
            format!("No suitable servers found: {message}"),
            13053,
        ),
        ErrorKind::Authentication { message, .. } => {
            Thrown::new(exception::AUTHENTICATION_EXCEPTION, message.as_str(), 11)
        }
        ErrorKind::Io(io) => Thrown::new(exception::CONNECTION_EXCEPTION, io.to_string(), 9001),
        ErrorKind::ConnectionPoolCleared { message, .. } => {
            Thrown::new(exception::CONNECTION_EXCEPTION, message.as_str(), 9001)
        }
        ErrorKind::InvalidArgument { message, .. } => exception::invalid_argument(message.as_str()),
        ErrorKind::Transaction { message, .. } => {
            Thrown::new(exception::RUNTIME_EXCEPTION, message.as_str(), 53)
        }
        _ => exception::runtime(error.to_string()),
    };
    with_labels(thrown, error.labels().iter().cloned())
}
