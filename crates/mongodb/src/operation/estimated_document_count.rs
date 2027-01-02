//! `MongoDB\Operation\EstimatedDocumentCount`: `count` without a filter,
//! from the collection's metadata.
//!
//! Upstream: mongodb/mongodb src/Operation/EstimatedDocumentCount.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{Check, Count, intersect};

/// `MongoDB\Operation\EstimatedDocumentCount`: `count` without a filter, from
/// the collection's metadata.
#[derive(Debug, Clone)]
pub struct EstimatedDocumentCount {
    database_name: String,
    collection_name: String,
    options: PhpArray,
}

impl EstimatedDocumentCount {
    /// `new EstimatedDocumentCount($databaseName, $collectionName,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.max_time_ms()?;
        check.read_concern()?;
        check.read_preference()?;
        check.session()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            options: intersect(
                options,
                &[
                    "comment",
                    "maxTimeMS",
                    "readConcern",
                    "readPreference",
                    "session",
                ],
            ),
        })
    }

    fn count(&self) -> Result<Count, Thrown> {
        Count::new(
            &self.database_name,
            &self.collection_name,
            &Value::Array(PhpArray::new()),
            &self.options,
        )
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<i64, Thrown> {
        self.count()?.execute(manager)
    }

    /// `getCommandDocument()`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        Ok(self.count()?.command_document())
    }
}
