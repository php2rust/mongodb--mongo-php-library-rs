//! `MongoDB\Operation\ClientBulkWriteCommand`: writes on several
//! collections with the `bulkWrite` command.
//!
//! Upstream: mongodb/mongodb src/Operation/ClientBulkWriteCommand.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWriteCommand, BulkWriteCommandResult, Manager};

use super::{Check, check_write_concern_in_transaction, unset_default_write_concern};
use crate::exception;

/// `MongoDB\Operation\ClientBulkWriteCommand`: writes on several collections
/// with the `bulkWrite` command.
#[derive(Debug, Clone)]
pub struct ClientBulkWriteCommand {
    bulk: BulkWriteCommand,
    options: PhpArray,
}

impl ClientBulkWriteCommand {
    /// `new ClientBulkWriteCommand($bulkWriteCommand, $options)`:
    /// `session` and `writeConcern`.
    pub fn new(bulk: &BulkWriteCommand, options: &PhpArray) -> Result<Self, Thrown> {
        if bulk.count()? == 0 {
            return Err(exception::invalid_argument("$bulkWriteCommand is empty"));
        }
        let check = Check(options);
        check.session()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Ok(Self {
            bulk: bulk.clone(),
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<BulkWriteCommandResult, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let options = self
            .options
            .iter()
            .filter(|(_, value)| !matches!(value, Value::Null))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        manager.execute_bulk_write_command(&self.bulk, &options)
    }
}
