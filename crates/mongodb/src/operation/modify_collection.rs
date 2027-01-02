//! `MongoDB\Operation\ModifyCollection`: the `collMod` command.
//!
//! Upstream: mongodb/mongodb src/Operation/ModifyCollection.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{
    Check, command_result, pick, run_command, unset_default_write_concern, write_execute_options,
};
use crate::exception;

/// `MongoDB\Operation\ModifyCollection`: the `collMod` command.
#[derive(Debug, Clone)]
pub struct ModifyCollection {
    database_name: String,
    collection_name: String,
    collection_options: PhpArray,
    options: PhpArray,
}

impl ModifyCollection {
    /// `new ModifyCollection($databaseName, $collectionName,
    /// $collectionOptions, $options)`: `comment`, `session`, `typeMap` and
    /// `writeConcern`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        collection_options: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if collection_options.is_empty() {
            return Err(exception::invalid_argument("$collectionOptions is empty"));
        }
        let check = Check(options);
        check.session()?;
        check.type_map()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            collection_options: collection_options.clone(),
            options,
        })
    }

    /// `execute($server)`: the command's reply.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        let mut command =
            PhpArray::from_iter([("collMod", Value::from(self.collection_name.as_str()))]);
        for (key, value) in &self.collection_options {
            if command.get(key).is_none() {
                command.insert(key.clone(), value.clone());
            }
        }
        for (key, value) in &pick(&self.options, &["comment"]) {
            command.insert(key.clone(), value.clone());
        }
        let cursor = run_command(
            manager,
            &self.database_name,
            command,
            &write_execute_options(&self.options),
        )?;
        command_result(&cursor, &self.options)
    }
}
