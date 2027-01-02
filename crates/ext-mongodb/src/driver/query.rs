//! `MongoDB\Driver\Query`: a filter and the options of a `find` command.
//!
//! Upstream: none

use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value, ops};

use super::ReadConcern;
use super::command::object_option;
use crate::bson::{from_php, from_php_value};
use crate::exception;

/// An option that is an integer of 0 or more.
fn non_negative(name: &str, value: &Value) -> Result<i64, Thrown> {
    let number = ops::to_int(value);
    if number < 0 {
        return Err(exception::invalid_argument(format!(
            "Expected \"{name}\" option to be >= 0, {number} given"
        )));
    }
    Ok(number)
}

/// `MongoDB\Driver\Query`: a filter and its options, for
/// `Manager::execute_query()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    filter: bson::Document,
    options: bson::Document,
    read_concern: Option<ReadConcern>,
    max_await_time_ms: Option<i64>,
}

impl Query {
    /// `new Query($filter, $queryOptions)`: `filter` is an array or an object,
    /// empty for all documents. The options are those of the `find` command,
    /// for example `limit`, `skip`, `sort` and `projection`.
    pub fn new(filter: &Value, options: &PhpArray) -> Result<Self, Thrown> {
        let filter = from_php(filter)?;
        let mut command_options = bson::Document::new();
        let mut read_concern = None;
        let mut max_await_time_ms = None;
        for (key, value) in options {
            let Some(name) = key.as_str().and_then(PhpString::to_str) else {
                continue;
            };
            let option = match name {
                "readConcern" => {
                    read_concern =
                        object_option::<ReadConcern>(options, name, ReadConcern::CLASS)?.cloned();
                    continue;
                }
                "maxAwaitTimeMS" => {
                    max_await_time_ms = Some(non_negative(name, value)?);
                    continue;
                }
                "allowDiskUse"
                | "allowPartialResults"
                | "awaitData"
                | "noCursorTimeout"
                | "oplogReplay"
                | "returnKey"
                | "showRecordId"
                | "singleBatch"
                | "tailable" => Bson::Boolean(value.is_truthy()),
                "batchSize" | "limit" | "skip" => from_php_value(&Value::Int(ops::to_int(value)))?,
                "maxTimeMS" => from_php_value(&Value::Int(non_negative(name, value)?))?,
                "collation" | "let" | "max" | "min" | "projection" | "sort" => {
                    if !matches!(value, Value::Array(_) | Value::Object(_)) {
                        return Err(exception::invalid_argument(format!(
                            "Expected \"{name}\" option to be array or object, {} given",
                            value.debug_type()
                        )));
                    }
                    Bson::Document(from_php(value)?)
                }
                "hint" => match value {
                    Value::String(_) => from_php_value(value)?,
                    Value::Array(_) | Value::Object(_) => Bson::Document(from_php(value)?),
                    other => {
                        return Err(exception::invalid_argument(format!(
                            "Expected \"hint\" option to be string, array, or object, {} given",
                            other.debug_type()
                        )));
                    }
                },
                "comment" => from_php_value(value)?,
                // The extension does not read other options.
                _ => continue,
            };
            command_options.insert(name, option);
        }
        Ok(Self {
            filter,
            options: command_options,
            read_concern,
            max_await_time_ms,
        })
    }

    /// The `find` command for collection `collection`. A negative limit is
    /// a single batch.
    pub(crate) fn command(&self, collection: &str) -> bson::Document {
        let mut command = bson::doc! { "find": collection, "filter": self.filter.clone() };
        for (key, value) in &self.options {
            command.insert(key.clone(), value.clone());
        }
        let limit = self.integer("limit");
        if limit < 0 {
            command.insert("limit", limit.saturating_neg());
            command.insert("singleBatch", true);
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

    /// An integer option, or 0.
    fn integer(&self, name: &str) -> i64 {
        match self.options.get(name) {
            Some(Bson::Int32(number)) => i64::from(*number),
            Some(Bson::Int64(number)) => *number,
            _ => 0,
        }
    }

    /// The `batchSize` of the getMore commands, or 0.
    pub(crate) fn batch_size(&self) -> i64 {
        self.integer("batchSize").saturating_abs()
    }

    /// The number of documents that the cursor can give, or 0.
    pub(crate) fn limit(&self) -> i64 {
        self.integer("limit").max(0)
    }

    /// The `maxTimeMS` of the getMore commands: `maxAwaitTimeMS`, for a
    /// cursor that waits for data.
    pub(crate) fn max_await_time_ms(&self) -> Option<i64> {
        self.max_await_time_ms
            .filter(|_| self.tailable() == (true, true))
    }

    /// Whether the query is tailable, and awaits data.
    pub fn tailable(&self) -> (bool, bool) {
        let flag = |name| matches!(self.options.get(name), Some(Bson::Boolean(true)));
        (flag("tailable"), flag("awaitData"))
    }
}
