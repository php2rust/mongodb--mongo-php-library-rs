//! `MongoDB\DeleteResult`.
//!
//! Upstream: mongodb/mongodb src/DeleteResult.php

use ext_mongodb::driver::WriteResult;
use php_value::Thrown;

/// `MongoDB\DeleteResult`: the result of a delete.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteResult {
    write_result: WriteResult,
}

impl DeleteResult {
    /// `new DeleteResult($writeResult)`.
    pub const fn new(write_result: WriteResult) -> Self {
        Self { write_result }
    }

    /// `getDeletedCount()`.
    pub fn deleted_count(&self) -> Result<i64, Thrown> {
        self.write_result.deleted_count()
    }

    /// `isAcknowledged()`.
    pub const fn is_acknowledged(&self) -> bool {
        self.write_result.is_acknowledged()
    }
}
