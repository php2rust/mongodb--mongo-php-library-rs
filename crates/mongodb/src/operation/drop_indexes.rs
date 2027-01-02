//! `MongoDB\Operation\DropIndexes`: the `dropIndexes` command.
//!
//! Upstream: mongodb/mongodb src/Operation/DropIndexes.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{
    Check, check_write_concern_in_transaction, pick, run_command, unset_default_write_concern,
    write_execute_options,
};
use crate::exception;

/// `MongoDB\Operation\DropIndexes`: the `dropIndexes` command.
#[derive(Debug, Clone)]
pub struct DropIndexes {
    database_name: String,
    collection_name: String,
    index_name: String,
    options: PhpArray,
}

impl DropIndexes {
    /// `new DropIndexes($databaseName, $collectionName, $indexName,
    /// $options)`: `"*"` drops every index but `_id`'s.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        index_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if index_name.is_empty() {
            return Err(exception::invalid_argument("$indexName cannot be empty"));
        }
        let check = Check(options);
        check.max_time_ms()?;
        check.session()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            index_name: index_name.to_owned(),
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut command = PhpArray::from_iter([
            ("dropIndexes", Value::from(self.collection_name.as_str())),
            ("index", Value::from(self.index_name.as_str())),
        ]);
        for (key, value) in &pick(&self.options, &["comment", "maxTimeMS"]) {
            command.insert(key.clone(), value.clone());
        }
        run_command(
            manager,
            &self.database_name,
            command,
            &write_execute_options(&self.options),
        )
        .map(drop)
    }
}
