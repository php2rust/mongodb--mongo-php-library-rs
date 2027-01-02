//! `MongoDB\Operation\CreateIndexes`: the `createIndexes` command.
//!
//! Upstream: mongodb/mongodb src/Operation/CreateIndexes.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{
    Check, check_write_concern_in_transaction, pick, run_command, unset_default_write_concern,
    write_execute_options,
};
use crate::exception;
use crate::functions::option;
use crate::model::IndexInput;

/// `MongoDB\Operation\CreateIndexes`: the `createIndexes` command.
#[derive(Debug, Clone)]
pub struct CreateIndexes {
    database_name: String,
    collection_name: String,
    indexes: Vec<IndexInput>,
    options: PhpArray,
}

impl CreateIndexes {
    /// `new CreateIndexes($databaseName, $collectionName, $indexes,
    /// $options)`: a list of index specifications (`key`, and optionally
    /// `name` and the other index options).
    pub fn new(
        database_name: &str,
        collection_name: &str,
        indexes: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if indexes.is_empty() {
            return Err(exception::invalid_argument("$indexes is empty"));
        }
        if !indexes.is_list() {
            return Err(exception::invalid_argument("$indexes is not a list"));
        }
        let mut inputs = Vec::new();
        for (index, specification) in indexes.values().enumerate() {
            let Value::Array(specification) = specification else {
                return Err(exception::invalid_type(
                    &format!("$index[{index}]"),
                    specification,
                    &["array"],
                ));
            };
            inputs.push(IndexInput::new(specification.clone())?);
        }
        if let Some(quorum) = option(options, "commitQuorum")
            && !matches!(quorum, Value::String(_) | Value::Int(_))
        {
            return Err(exception::invalid_type(
                "\"commitQuorum\" option",
                quorum,
                &["integer", "string"],
            ));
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
            indexes: inputs,
            options,
        })
    }

    /// `execute($server)`: the names of the indexes.
    pub fn execute(&self, manager: &Manager) -> Result<Vec<String>, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut command = PhpArray::from_iter([
            ("createIndexes", Value::from(self.collection_name.as_str())),
            (
                "indexes",
                Value::Array(PhpArray::list(
                    self.indexes.iter().cloned().map(IndexInput::object),
                )),
            ),
        ]);
        for (key, value) in &pick(&self.options, &["commitQuorum", "comment", "maxTimeMS"]) {
            command.insert(key.clone(), value.clone());
        }
        run_command(
            manager,
            &self.database_name,
            command,
            &write_execute_options(&self.options),
        )?;
        Ok(self.indexes.iter().map(IndexInput::name).collect())
    }
}
