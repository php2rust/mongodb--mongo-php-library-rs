//! `MongoDB\Operation\DropCollection`: the `drop` command; a missing
//! collection is not an error.
//!
//! Upstream: mongodb/mongodb src/Operation/DropCollection.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;
use php2rs_ext_mongodb::exception::{COMMAND_EXCEPTION, is_a};

use super::{
    Check, check_write_concern_in_transaction, pick, run_command, unset_default_write_concern,
    write_execute_options,
};

/// The server's `NamespaceNotFound` code.
const ERROR_CODE_NAMESPACE_NOT_FOUND: i64 = 26;

/// `MongoDB\Operation\DropCollection`: the `drop` command; a missing collection
/// is not an error.
#[derive(Debug, Clone)]
pub struct DropCollection {
    database_name: String,
    collection_name: String,
    options: PhpArray,
}

impl DropCollection {
    /// `new DropCollection($databaseName, $collectionName, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.session()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut command =
            PhpArray::from_iter([("drop", Value::from(self.collection_name.as_str()))]);
        for (key, value) in &pick(&self.options, &["comment"]) {
            command.insert(key.clone(), value.clone());
        }
        match run_command(
            manager,
            &self.database_name,
            command,
            &write_execute_options(&self.options),
        ) {
            Ok(_) => Ok(()),
            Err(thrown)
                if is_a(&thrown.class, COMMAND_EXCEPTION)
                    && thrown.code == ERROR_CODE_NAMESPACE_NOT_FOUND =>
            {
                Ok(())
            }
            Err(thrown) => Err(thrown),
        }
    }
}
