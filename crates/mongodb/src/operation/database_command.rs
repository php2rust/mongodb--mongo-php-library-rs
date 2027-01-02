//! `MongoDB\Operation\DatabaseCommand`: any command, as a cursor over its
//! results.
//!
//! Upstream: mongodb/mongodb src/Operation/DatabaseCommand.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{Command, Cursor, Manager};

use super::{Check, pick, type_map};
use crate::exception;
use crate::functions::is_document;

/// `MongoDB\Operation\DatabaseCommand`: any command, as a cursor over its
/// results.
#[derive(Debug, Clone)]
pub struct DatabaseCommand {
    database_name: String,
    command: Command,
    options: PhpArray,
}

impl DatabaseCommand {
    /// `new DatabaseCommand($databaseName, $command, $options)`:
    /// `readPreference`, `session` and `typeMap`.
    pub fn new(database_name: &str, command: &Value, options: &PhpArray) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\DatabaseCommand::__construct",
            2,
            "command",
            command,
        )?;
        if !is_document(command) {
            return Err(exception::expected_document_type("$command", command));
        }
        let check = Check(options);
        check.read_preference()?;
        check.session()?;
        check.type_map()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            command: Command::new(command, &PhpArray::new())?,
            options: options.clone(),
        })
    }

    /// `new DatabaseCommand($databaseName, $command, $options)` with a
    /// `Command` object.
    pub fn from_command(
        database_name: &str,
        command: Command,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.read_preference()?;
        check.session()?;
        check.type_map()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            command,
            options: options.clone(),
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<Cursor, Thrown> {
        let cursor = manager.execute_command(
            &self.database_name,
            &self.command,
            &pick(&self.options, &["readPreference", "session"]),
        )?;
        if let Some(type_map) = type_map(&self.options)? {
            cursor.set_parsed_type_map(type_map)?;
        }
        Ok(cursor)
    }
}
