//! `MongoDB\InsertManyResult`.
//!
//! Upstream: mongodb/mongodb src/InsertManyResult.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown};
use php2rs_ext_mongodb::driver::WriteResult;

/// `MongoDB\InsertManyResult`: the result of `insertMany()`.
#[derive(Debug, Clone, PartialEq)]
pub struct InsertManyResult {
    write_result: WriteResult,
    inserted_ids: PhpArray,
}

impl InsertManyResult {
    /// `new InsertManyResult($writeResult, $insertedIds)`.
    pub const fn new(write_result: WriteResult, inserted_ids: PhpArray) -> Self {
        Self {
            write_result,
            inserted_ids,
        }
    }

    /// `getInsertedCount()`.
    pub fn inserted_count(&self) -> Result<i64, Thrown> {
        self.write_result.inserted_count()
    }

    /// `getInsertedIds()`: each document's index => its `_id`.
    pub const fn inserted_ids(&self) -> &PhpArray {
        &self.inserted_ids
    }

    /// `isAcknowledged()`.
    pub const fn is_acknowledged(&self) -> bool {
        self.write_result.is_acknowledged()
    }
}
