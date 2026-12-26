//! The exception classes of ext-mongodb (`MongoDB\Driver\Exception\*`) and
//! the class hierarchy that `instanceof` checks on a [`Thrown`] walk.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};

/// A class hierarchy: each class with its parent class and interfaces.
pub type Hierarchy = &'static [(&'static str, &'static [&'static str])];

/// `MongoDB\Driver\Exception\Exception`.
pub const EXCEPTION: &str = "MongoDB\\Driver\\Exception\\Exception";
/// `MongoDB\Driver\Exception\RuntimeException`.
pub const RUNTIME_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\RuntimeException";
/// `MongoDB\Driver\Exception\ServerException`.
pub const SERVER_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\ServerException";
/// `MongoDB\Driver\Exception\CommandException`.
pub const COMMAND_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\CommandException";
/// `MongoDB\Driver\Exception\ExecutionTimeoutException`.
pub const EXECUTION_TIMEOUT_EXCEPTION: &str =
    "MongoDB\\Driver\\Exception\\ExecutionTimeoutException";
/// `MongoDB\Driver\Exception\WriteException`.
pub const WRITE_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\WriteException";
/// `MongoDB\Driver\Exception\BulkWriteException`.
pub const BULK_WRITE_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\BulkWriteException";
/// `MongoDB\Driver\Exception\BulkWriteCommandException`.
pub const BULK_WRITE_COMMAND_EXCEPTION: &str =
    "MongoDB\\Driver\\Exception\\BulkWriteCommandException";
/// `MongoDB\Driver\Exception\ConnectionException`.
pub const CONNECTION_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\ConnectionException";
/// `MongoDB\Driver\Exception\AuthenticationException`.
pub const AUTHENTICATION_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\AuthenticationException";
/// `MongoDB\Driver\Exception\ConnectionTimeoutException`.
pub const CONNECTION_TIMEOUT_EXCEPTION: &str =
    "MongoDB\\Driver\\Exception\\ConnectionTimeoutException";
/// `MongoDB\Driver\Exception\SSLConnectionException`.
pub const SSL_CONNECTION_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\SSLConnectionException";
/// `MongoDB\Driver\Exception\EncryptionException`.
pub const ENCRYPTION_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\EncryptionException";
/// `MongoDB\Driver\Exception\InvalidArgumentException`.
pub const INVALID_ARGUMENT_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\InvalidArgumentException";
/// `MongoDB\Driver\Exception\LogicException`.
pub const LOGIC_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\LogicException";
/// `MongoDB\Driver\Exception\UnexpectedValueException`.
pub const UNEXPECTED_VALUE_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\UnexpectedValueException";

/// ext-mongodb's exception classes.
pub static HIERARCHY: Hierarchy = &[
    (EXCEPTION, &["Throwable"]),
    (RUNTIME_EXCEPTION, &["RuntimeException", EXCEPTION]),
    (SERVER_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (COMMAND_EXCEPTION, &[SERVER_EXCEPTION]),
    (EXECUTION_TIMEOUT_EXCEPTION, &[SERVER_EXCEPTION]),
    (WRITE_EXCEPTION, &[SERVER_EXCEPTION]),
    (BULK_WRITE_EXCEPTION, &[WRITE_EXCEPTION]),
    (BULK_WRITE_COMMAND_EXCEPTION, &[SERVER_EXCEPTION]),
    (CONNECTION_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (AUTHENTICATION_EXCEPTION, &[CONNECTION_EXCEPTION]),
    (CONNECTION_TIMEOUT_EXCEPTION, &[CONNECTION_EXCEPTION]),
    (SSL_CONNECTION_EXCEPTION, &[CONNECTION_EXCEPTION]),
    (ENCRYPTION_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (
        INVALID_ARGUMENT_EXCEPTION,
        &["InvalidArgumentException", EXCEPTION],
    ),
    (LOGIC_EXCEPTION, &["LogicException", EXCEPTION]),
    (
        UNEXPECTED_VALUE_EXCEPTION,
        &["UnexpectedValueException", EXCEPTION],
    ),
];

/// PHP's own exception classes.
pub static BUILTIN: Hierarchy = &[
    ("Exception", &["Throwable"]),
    ("Error", &["Throwable"]),
    ("TypeError", &["Error"]),
    ("ValueError", &["Error"]),
    ("ArgumentCountError", &["TypeError"]),
    ("ErrorException", &["Exception"]),
    ("LogicException", &["Exception"]),
    ("BadFunctionCallException", &["LogicException"]),
    ("BadMethodCallException", &["BadFunctionCallException"]),
    ("DomainException", &["LogicException"]),
    ("InvalidArgumentException", &["LogicException"]),
    ("LengthException", &["LogicException"]),
    ("OutOfRangeException", &["LogicException"]),
    ("RuntimeException", &["Exception"]),
    ("OutOfBoundsException", &["RuntimeException"]),
    ("OverflowException", &["RuntimeException"]),
    ("RangeException", &["RuntimeException"]),
    ("UnderflowException", &["RuntimeException"]),
    ("UnexpectedValueException", &["RuntimeException"]),
];

/// `$class` is `$parent` or one of its subclasses or implementations,
/// looked up in `hierarchies` (names compare without case).
pub fn is_a_in(class: &str, parent: &str, hierarchies: &[Hierarchy]) -> bool {
    let class = class.trim_start_matches('\\');
    let parent = parent.trim_start_matches('\\');
    if class.eq_ignore_ascii_case(parent) {
        return true;
    }
    hierarchies
        .iter()
        .flat_map(|hierarchy| hierarchy.iter())
        .filter(|(name, _)| name.eq_ignore_ascii_case(class))
        .any(|(_, parents)| {
            parents
                .iter()
                .any(|next| is_a_in(next, parent, hierarchies))
        })
}

/// [`is_a_in`] over ext-mongodb's and PHP's classes.
pub fn is_a(class: &str, parent: &str) -> bool {
    is_a_in(class, parent, &[HIERARCHY, BUILTIN])
}

/// A `MongoDB\Driver\Exception\InvalidArgumentException`.
pub fn invalid_argument(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(INVALID_ARGUMENT_EXCEPTION, message, 0)
}

/// A `MongoDB\Driver\Exception\UnexpectedValueException`.
pub fn unexpected_value(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(UNEXPECTED_VALUE_EXCEPTION, message, 0)
}

/// A `MongoDB\Driver\Exception\LogicException`.
pub fn logic(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(LOGIC_EXCEPTION, message, 0)
}

/// A `MongoDB\Driver\Exception\RuntimeException`.
pub fn runtime(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(RUNTIME_EXCEPTION, message, 0)
}

/// A `MongoDB\Driver\Exception\CommandException` with the server's reply
/// (`getResultDocument()`).
pub fn command(message: impl Into<PhpString>, code: i64, result_document: Value) -> Thrown {
    Thrown::new(COMMAND_EXCEPTION, message, code).with_property("resultDocument", result_document)
}

/// PHP's `TypeError`.
pub fn type_error(message: impl Into<PhpString>) -> Thrown {
    Thrown::new("TypeError", message, 0)
}
