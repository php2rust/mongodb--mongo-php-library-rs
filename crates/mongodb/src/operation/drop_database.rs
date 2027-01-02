//! `MongoDB\Operation\DropDatabase`: the `dropDatabase` command.
//!
//! Upstream: mongodb/mongodb src/Operation/DropDatabase.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{Check, pick, run_command, unset_default_write_concern, write_execute_options};

/// `MongoDB\Operation\DropDatabase`: the `dropDatabase` command.
#[derive(Debug, Clone)]
pub struct DropDatabase {
    database_name: String,
    options: PhpArray,
}

impl DropDatabase {
    /// `new DropDatabase($databaseName, $options)`.
    pub fn new(database_name: &str, options: &PhpArray) -> Result<Self, Thrown> {
        let check = Check(options);
        check.session()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Ok(Self {
            database_name: database_name.to_owned(),
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        let mut command = PhpArray::from_iter([("dropDatabase", Value::Int(1))]);
        for (key, value) in &pick(&self.options, &["comment"]) {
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
