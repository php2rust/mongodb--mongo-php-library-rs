//! `MongoDB\UpdateResult`.
//!
//! Upstream: mongodb/mongodb src/UpdateResult.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_ext_mongodb::driver::WriteResult;

/// `MongoDB\UpdateResult`: the result of an update or replace.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateResult {
    write_result: WriteResult,
}

impl UpdateResult {
    /// `new UpdateResult($writeResult)`.
    pub const fn new(write_result: WriteResult) -> Self {
        Self { write_result }
    }

    /// `getMatchedCount()`.
    pub fn matched_count(&self) -> Result<i64, Thrown> {
        self.write_result.matched_count()
    }

    /// `getModifiedCount()`.
    pub fn modified_count(&self) -> Result<i64, Thrown> {
        self.write_result.modified_count()
    }

    /// `getUpsertedCount()`.
    pub fn upserted_count(&self) -> Result<i64, Thrown> {
        self.write_result.upserted_count()
    }

    /// `getUpsertedId()`: the first upserted `_id`, or `null`.
    pub fn upserted_id(&self) -> Result<Value, Thrown> {
        Ok(self
            .write_result
            .upserted_ids()?
            .values()
            .next()
            .cloned()
            .unwrap_or_default())
    }

    /// `isAcknowledged()`.
    pub const fn is_acknowledged(&self) -> bool {
        self.write_result.is_acknowledged()
    }
}
