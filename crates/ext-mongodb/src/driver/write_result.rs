//! `MongoDB\Driver\WriteResult`, `WriteError` and `WriteConcernError`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use super::{Server, WriteConcern};
use crate::exception;

/// `MongoDB\Driver\WriteError`: one write the server refused.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteError {
    /// `getCode()`.
    pub code: i64,
    /// `getIndex()`: the write's position in the bulk write.
    pub index: i64,
    /// `getMessage()`.
    pub message: String,
    /// `getInfo()`: the server's `errInfo`, if any.
    pub info: Option<Value>,
}

impl PhpObject for WriteError {
    fn class(&self) -> &'static str {
        "MongoDB\\Driver\\WriteError"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("message", Value::from(self.message.as_str())),
            ("code", Value::Int(self.code)),
            ("index", Value::Int(self.index)),
            ("info", self.info.clone().unwrap_or_default()),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getcode" => Value::Int(self.code),
            "getindex" => Value::Int(self.index),
            "getmessage" => Value::from(self.message.as_str()),
            "getinfo" => self.info.clone().unwrap_or_default(),
            _ => return None,
        }))
    }
}

/// `MongoDB\Driver\WriteConcernError`.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteConcernError {
    /// `getCode()`.
    pub code: i64,
    /// `getMessage()`.
    pub message: String,
    /// `getInfo()`.
    pub info: Option<Value>,
}

impl PhpObject for WriteConcernError {
    fn class(&self) -> &'static str {
        "MongoDB\\Driver\\WriteConcernError"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("message", Value::from(self.message.as_str())),
            ("code", Value::Int(self.code)),
            ("info", self.info.clone().unwrap_or_default()),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getcode" => Value::Int(self.code),
            "getmessage" => Value::from(self.message.as_str()),
            "getinfo" => self.info.clone().unwrap_or_default(),
            _ => return None,
        }))
    }
}

/// `MongoDB\Driver\WriteResult`: what a bulk write did.
#[derive(Debug, Clone, Default)]
pub struct WriteResult {
    pub(crate) inserted: i64,
    pub(crate) matched: i64,
    pub(crate) modified: i64,
    pub(crate) deleted: i64,
    pub(crate) upserted: Vec<(i64, Value)>,
    pub(crate) write_errors: Vec<WriteError>,
    pub(crate) write_concern_error: Option<WriteConcernError>,
    pub(crate) acknowledged: bool,
    /// The error labels of the replies.
    pub(crate) labels: Vec<String>,
    pub(crate) server: Option<Server>,
    pub(crate) write_concern: WriteConcern,
    /// The replies of the commands that failed as a whole.
    pub(crate) error_replies: Vec<Value>,
}

impl WriteResult {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\WriteResult";

    /// The extension's error for a count of an unacknowledged write.
    fn acknowledged(&self, method: &str) -> Result<(), Thrown> {
        if self.acknowledged {
            Ok(())
        } else {
            Err(exception::logic(format!(
                "{}::{method}() should not be called for an unacknowledged write result",
                Self::CLASS
            )))
        }
    }

    /// `getInsertedCount()`: without the upserted documents. An error when the
    /// write was not acknowledged.
    pub fn inserted_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getInsertedCount")
            .map(|()| self.inserted)
    }

    /// `getMatchedCount()`: how many documents the filters of the updates
    /// found. An error when the write was not acknowledged.
    pub fn matched_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getMatchedCount").map(|()| self.matched)
    }

    /// `getModifiedCount()`: how many documents the updates changed. An error
    /// when the write was not acknowledged.
    pub fn modified_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getModifiedCount")
            .map(|()| self.modified)
    }

    /// `getDeletedCount()`: an error when the write was not acknowledged.
    pub fn deleted_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getDeletedCount").map(|()| self.deleted)
    }

    /// `getUpsertedCount()`: how many documents the updates inserted because
    /// they found none. An error when the write was not acknowledged.
    pub fn upserted_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getUpsertedCount")
            .map(|()| i64::try_from(self.upserted.len()).unwrap_or(i64::MAX))
    }

    /// `getUpsertedIds()`: the write's index => the upserted `_id`.
    pub fn upserted_ids(&self) -> Result<PhpArray, Thrown> {
        self.acknowledged("getUpsertedIds").map(|()| {
            self.upserted
                .iter()
                .map(|(index, id)| (*index, id.clone()))
                .collect()
        })
    }

    /// `getWriteErrors()`: one for each write that failed.
    pub fn write_errors(&self) -> &[WriteError] {
        &self.write_errors
    }

    /// `getWriteConcernError()`.
    pub const fn write_concern_error(&self) -> Option<&WriteConcernError> {
        self.write_concern_error.as_ref()
    }

    /// `getErrorReplies()`: the reply of a command that failed as a whole.
    pub fn error_replies(&self) -> &[Value] {
        &self.error_replies
    }

    /// `getServer()`.
    pub const fn server(&self) -> Option<&Server> {
        self.server.as_ref()
    }

    /// `isAcknowledged()`: `false` with the write concern 0: the counts are not
    /// available.
    pub const fn is_acknowledged(&self) -> bool {
        self.acknowledged
    }
}

impl PhpObject for WriteResult {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let count = |count: Result<i64, Thrown>| count.map_or(Value::Null, Value::Int);
        PhpArray::from_iter([
            ("insertedCount", count(self.inserted_count())),
            ("matchedCount", count(self.matched_count())),
            ("modifiedCount", count(self.modified_count())),
            ("deletedCount", count(self.deleted_count())),
            ("upsertedCount", count(self.upserted_count())),
            (
                "server",
                self.server.clone().map_or(Value::Null, Value::new_object),
            ),
            (
                "upsertedIds",
                Value::Array(self.upserted_ids().unwrap_or_default()),
            ),
            ("writeErrors", self.write_error_objects()),
            ("writeConcernError", self.write_concern_error_object()),
            ("writeConcern", self.write_concern.clone().object()),
            (
                "errorReplies",
                Value::Array(PhpArray::list(self.error_replies.iter().cloned())),
            ),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let count: fn(&Self) -> Result<i64, Thrown> = match name.to_ascii_lowercase().as_str() {
            "getinsertedcount" => Self::inserted_count,
            "getmatchedcount" => Self::matched_count,
            "getmodifiedcount" => Self::modified_count,
            "getdeletedcount" => Self::deleted_count,
            "getupsertedcount" => Self::upserted_count,
            "getupsertedids" => return Some(self.upserted_ids().map(Value::Array)),
            _ => return self.other_method(name),
        };
        Some(count(self).map(Value::Int))
    }
}

impl WriteResult {
    fn write_error_objects(&self) -> Value {
        let errors = self.write_errors.iter().cloned();
        Value::Array(PhpArray::list(errors.map(Value::new_object)))
    }

    fn write_concern_error_object(&self) -> Value {
        self.write_concern_error
            .clone()
            .map_or(Value::Null, Value::new_object)
    }

    fn other_method(&self, name: &str) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getserver" => self.server.clone().map_or(Value::Null, Value::new_object),
            "isacknowledged" => Value::Bool(self.acknowledged),
            "getwriteerrors" => self.write_error_objects(),
            "getwriteconcernerror" => self.write_concern_error_object(),
            "geterrorreplies" => Value::Array(PhpArray::list(self.error_replies.iter().cloned())),
            _ => return None,
        }))
    }
}
