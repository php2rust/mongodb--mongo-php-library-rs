//! The extension's exceptions for the Rust driver's errors.
//!
//! Upstream: none

use mongodb::error::{Error, ErrorKind};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use crate::exception;

/// The server's error code for an operation that ran out of time
/// (`MaxTimeMSExpired`), which the extension throws as an
/// `ExecutionTimeoutException`.
const MAX_TIME_MS_EXPIRED: i32 = 50;

/// The exception the extension throws for the driver's `error`.
///
/// A server error is a `CommandException` with the server's code and
/// message (`getResultDocument()` rebuilt from them); server selection
/// failing is a `ConnectionTimeoutException` with libmongoc's code 13053;
/// a network error a `ConnectionException`; an authentication failure an
/// `AuthenticationException`.
pub fn from_driver_error(error: &Error) -> Thrown {
    match &*error.kind {
        ErrorKind::Command(command) => {
            let result = PhpArray::from_iter([
                ("ok", Value::Int(0)),
                ("errmsg", Value::from(command.message.as_str())),
                ("code", Value::Int(i64::from(command.code))),
                ("codeName", Value::from(command.code_name.as_str())),
            ]);
            if command.code == MAX_TIME_MS_EXPIRED {
                return Thrown::new(
                    exception::EXECUTION_TIMEOUT_EXCEPTION,
                    command.message.as_str(),
                    i64::from(command.code),
                );
            }
            exception::command(
                command.message.as_str(),
                i64::from(command.code),
                Value::Array(result),
            )
        }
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
        _ => exception::runtime(error.to_string()),
    }
}
