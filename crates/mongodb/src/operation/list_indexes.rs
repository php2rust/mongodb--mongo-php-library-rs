//! `MongoDB\Operation\ListIndexes`: the `listIndexes` command; a missing
//! collection or database has no indexes.
//!
//! Upstream: mongodb/mongodb src/Operation/ListIndexes.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::Manager;
use php2rs_ext_mongodb::exception::{COMMAND_EXCEPTION, is_a};

use super::{Check, pick, run_read_command};
use crate::model::IndexInfo;

/// The server's `NamespaceNotFound` and `DatabaseNotFound` codes.
const NOT_FOUND: [i64; 2] = [26, 60];

/// `MongoDB\Operation\ListIndexes`: the `listIndexes` command; a missing
/// collection or database has no indexes.
#[derive(Debug, Clone)]
pub struct ListIndexes {
    database_name: String,
    collection_name: String,
    options: PhpArray,
}

impl ListIndexes {
    /// `new ListIndexes($databaseName, $collectionName, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.max_time_ms()?;
        check.session()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            options: options.clone(),
        })
    }

    /// `execute($server)`: each index's info (read in full, where
    /// upstream gives a `CachingIterator`).
    pub fn execute(&self, manager: &Manager) -> Result<Vec<IndexInfo>, Thrown> {
        let mut command =
            PhpArray::from_iter([("listIndexes", Value::from(self.collection_name.as_str()))]);
        for (key, value) in &pick(&self.options, &["comment", "maxTimeMS"]) {
            command.insert(key.clone(), value.clone());
        }
        let cursor = match run_read_command(
            manager,
            &self.database_name,
            command,
            &pick(&self.options, &["session"]),
        ) {
            Ok(cursor) => cursor,
            Err(thrown)
                if is_a(&thrown.class, COMMAND_EXCEPTION) && NOT_FOUND.contains(&thrown.code) =>
            {
                return Ok(Vec::new());
            }
            Err(thrown) => return Err(thrown),
        };
        cursor.set_parsed_type_map(TypeMap {
            root: Some(TypeMapEntry::Array),
            document: Some(TypeMapEntry::Array),
            ..TypeMap::default()
        })?;
        cursor
            .to_array()?
            .into_iter()
            .map(|info| {
                Ok(IndexInfo::new(match info {
                    Value::Array(info) => info,
                    _ => PhpArray::new(),
                }))
            })
            .collect()
    }
}
