//! `MongoDB\BulkWriteResult`.
//!
//! Upstream: mongodb/mongodb src/BulkWriteResult.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown};
use php2rs_ext_mongodb::driver::WriteResult;

/// `MongoDB\BulkWriteResult`: the result of `bulkWrite()`.
#[derive(Debug, Clone, PartialEq)]
pub struct BulkWriteResult {
    write_result: WriteResult,
    inserted_ids: PhpArray,
}

impl BulkWriteResult {
    /// `new BulkWriteResult($writeResult, $insertedIds)`.
    pub const fn new(write_result: WriteResult, inserted_ids: PhpArray) -> Self {
        Self {
            write_result,
            inserted_ids,
        }
    }

    /// `getDeletedCount()`.
    pub fn deleted_count(&self) -> Result<i64, Thrown> {
        self.write_result.deleted_count()
    }

    /// `getInsertedCount()`.
    pub fn inserted_count(&self) -> Result<i64, Thrown> {
        self.write_result.inserted_count()
    }

    /// `getInsertedIds()`: each insert's operation index => its `_id`.
    pub const fn inserted_ids(&self) -> &PhpArray {
        &self.inserted_ids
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

    /// `getUpsertedIds()`.
    pub fn upserted_ids(&self) -> Result<PhpArray, Thrown> {
        self.write_result.upserted_ids()
    }

    /// `isAcknowledged()`.
    pub const fn is_acknowledged(&self) -> bool {
        self.write_result.is_acknowledged()
    }
}
