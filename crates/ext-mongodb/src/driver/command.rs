//! `MongoDB\Driver\Command` and the type checks of the execute options.
//!
//! Upstream: none

use mongodb::bson;
use php_value::{Key, PhpArray, Thrown, Value};

use crate::bson::from_php;
use crate::exception;

/// `MongoDB\Driver\Command`: a command document and its cursor options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    document: bson::Document,
    max_await_time_ms: Option<i64>,
}

impl Command {
    /// `new Command($document, $commandOptions)`.
    pub fn new(document: &Value, options: &PhpArray) -> Result<Self, Thrown> {
        let max_await_time_ms = match options.get(&Key::from("maxAwaitTimeMS")) {
            None | Some(Value::Null) => None,
            Some(Value::Int(ms)) if *ms < 0 => {
                return Err(exception::invalid_argument(format!(
                    "Expected \"maxAwaitTimeMS\" option to be >= 0, {ms} given"
                )));
            }
            Some(Value::Int(ms)) => Some(*ms),
            Some(other) => {
                return Err(exception::invalid_argument(format!(
                    "Expected \"maxAwaitTimeMS\" option to be integer, {} given",
                    other.debug_type()
                )));
            }
        };
        Ok(Self {
            document: from_php(document)?,
            max_await_time_ms,
        })
    }

    /// A command of the driver's document type.
    pub const fn from_document(document: bson::Document) -> Self {
        Self {
            document,
            max_await_time_ms: None,
        }
    }

    /// The command document.
    pub const fn document(&self) -> &bson::Document {
        &self.document
    }

    /// The `maxAwaitTimeMS` of the command's getMore commands.
    pub const fn max_await_time_ms(&self) -> Option<i64> {
        self.max_await_time_ms
    }
}

/// The option `name` of an execute-options array, which must be an object
/// of `class` (`T`) when set: the extension's type check.
pub fn object_option<'a, T: php_value::PhpObject>(
    options: &'a PhpArray,
    name: &str,
    class: &str,
) -> Result<Option<&'a T>, Thrown> {
    match options.get(&Key::from(name)) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(object)) => object.downcast_ref::<T>().map(Some).ok_or_else(|| {
            exception::invalid_argument(format!(
                "Expected \"{name}\" option to be {class}, {} given",
                object.class()
            ))
        }),
        Some(other) => Err(exception::invalid_argument(format!(
            "Expected \"{name}\" option to be {class}, {} given",
            other.debug_type()
        ))),
    }
}
