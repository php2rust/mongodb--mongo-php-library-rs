//! `MongoDB\Operation\RenameCollection`: the `renameCollection` command.
//!
//! Upstream: mongodb/mongodb src/Operation/RenameCollection.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{
    Check, check_write_concern_in_transaction, pick, run_command, unset_default_write_concern,
    write_execute_options,
};
use crate::functions::create_namespace;

/// `MongoDB\Operation\RenameCollection`: the `renameCollection` command.
#[derive(Debug, Clone)]
pub struct RenameCollection {
    from_namespace: String,
    to_namespace: String,
    options: PhpArray,
}

impl RenameCollection {
    /// `new RenameCollection($fromDatabaseName, $fromCollectionName,
    /// $toDatabaseName, $toCollectionName, $options)`.
    pub fn new(
        from_database_name: &str,
        from_collection_name: &str,
        to_database_name: &str,
        to_collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.session()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Check(&options).boolean("dropTarget")?;
        Ok(Self {
            from_namespace: create_namespace(from_database_name, from_collection_name)?,
            to_namespace: create_namespace(to_database_name, to_collection_name)?,
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut command = PhpArray::from_iter([
            (
                "renameCollection",
                Value::from(self.from_namespace.as_str()),
            ),
            ("to", Value::from(self.to_namespace.as_str())),
        ]);
        for (key, value) in &pick(&self.options, &["comment", "dropTarget"]) {
            command.insert(key.clone(), value.clone());
        }
        run_command(
            manager,
            "admin",
            command,
            &write_execute_options(&self.options),
        )
        .map(drop)
    }
}
