//! `MongoDB\InsertOneResult`.
//!
//! Upstream: mongodb/mongodb src/InsertOneResult.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_ext_mongodb::driver::WriteResult;

/// `MongoDB\InsertOneResult`: the result of `insertOne()`.
#[derive(Debug, Clone, PartialEq)]
pub struct InsertOneResult {
    write_result: WriteResult,
    inserted_id: Value,
}

impl InsertOneResult {
    /// `new InsertOneResult($writeResult, $insertedId)`.
    pub const fn new(write_result: WriteResult, inserted_id: Value) -> Self {
        Self {
            write_result,
            inserted_id,
        }
    }

    /// `getInsertedCount()`.
    pub fn inserted_count(&self) -> Result<i64, Thrown> {
        self.write_result.inserted_count()
    }

    /// `getInsertedId()`: the document's `_id`, generated or given.
    pub const fn inserted_id(&self) -> &Value {
        &self.inserted_id
    }

    /// `isAcknowledged()`.
    pub const fn is_acknowledged(&self) -> bool {
        self.write_result.is_acknowledged()
    }
}
