//! `MongoDB\Driver\Query`: a filter and the options of a `find` command.
//!
//! Upstream: none

use mongodb::bson::{self, Bson};
use php_value::{PhpArray, Thrown, Value};

use super::ReadConcern;
use crate::bson::{from_php, from_php_value};
use crate::exception;

/// `MongoDB\Driver\Query`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    filter: bson::Document,
    options: bson::Document,
    read_concern: Option<ReadConcern>,
    max_await_time_ms: Option<i64>,
}

impl Query {
    /// `new Query($filter, $queryOptions)`.
    pub fn new(filter: &Value, options: &PhpArray) -> Result<Self, Thrown> {
        let filter = from_php(filter)?;
        let mut command_options = bson::Document::new();
        let mut read_concern = None;
        let mut max_await_time_ms = None;
        for (key, value) in options {
            let name = key.bytes();
            let name = String::from_utf8_lossy(&name).into_owned();
            match name.as_str() {
                "readConcern" => {
                    if let Value::Object(object) = value
                        && let Some(concern) = object.downcast_ref::<ReadConcern>()
                    {
                        read_concern = Some(concern.clone());
                    } else if !value.is_null() {
                        return Err(exception::invalid_argument(format!(
                            "Expected \"readConcern\" option to be {}, {} given",
                            ReadConcern::CLASS,
                            value.debug_type()
                        )));
                    }
                }
                "maxAwaitTimeMS" => {
                    if let Value::Int(ms) = value {
                        max_await_time_ms = Some(*ms);
                    }
                }
                "modifiers" | "exhaust" => {}
                _ => {
                    command_options.insert(name, from_php_value(value)?);
                }
            }
        }
        Ok(Self {
            filter,
            options: command_options,
            read_concern,
            max_await_time_ms,
        })
    }

    /// The `find` command for collection `collection`.
    pub fn command(&self, collection: &str) -> bson::Document {
        let mut command = bson::doc! { "find": collection, "filter": self.filter.clone() };
        for (key, value) in &self.options {
            command.insert(key.clone(), value.clone());
        }
        if let Some(concern) = self
            .read_concern
            .as_ref()
            .filter(|concern| !concern.is_default())
        {
            command.insert("readConcern", concern.to_document());
        }
        command
    }

    /// The `batchSize` the getMore commands use.
    pub fn batch_size(&self) -> Option<u32> {
        match self.options.get("batchSize") {
            Some(Bson::Int32(size)) => u32::try_from(*size).ok(),
            Some(Bson::Int64(size)) => u32::try_from(*size).ok(),
            _ => None,
        }
    }

    /// The `maxAwaitTimeMS` of the getMore commands.
    pub const fn max_await_time_ms(&self) -> Option<i64> {
        self.max_await_time_ms
    }

    /// Whether the query is tailable, and awaits data.
    pub fn tailable(&self) -> (bool, bool) {
        let flag = |name| matches!(self.options.get(name), Some(Bson::Boolean(true)));
        (flag("tailable"), flag("awaitData"))
    }

    /// The comment the getMore commands repeat.
    pub fn comment(&self) -> Option<&Bson> {
        self.options.get("comment")
    }
}
