//! `MongoDB\Operation\FindOne`: the first document `find` gives.
//!
//! Upstream: mongodb/mongodb src/Operation/FindOne.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::Find;

/// `MongoDB\Operation\FindOne`: the first document `find` gives.
#[derive(Debug, Clone)]
pub struct FindOne(Find);

impl FindOne {
    /// `new FindOne($databaseName, $collectionName, $filter, $options)`:
    /// `Find` with `limit` 1.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let mut merged = PhpArray::from_iter([("limit", Value::Int(1))]);
        for (key, value) in options {
            if *key.bytes() != *b"limit" {
                merged.insert(key.clone(), value.clone());
            }
        }
        Find::new(database_name, collection_name, filter, &merged).map(Self)
    }

    /// `execute($server)`: the document, or `null`.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        let cursor = self.0.execute(manager)?;
        Ok(cursor.to_array()?.into_iter().next().unwrap_or_default())
    }

    /// `getCommandDocument()`.
    pub fn command_document(&self) -> PhpArray {
        self.0.command_document()
    }
}
