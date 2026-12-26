//! `MongoDB\Operation\ListDatabases` and `ListDatabaseNames`, on the
//! `MongoDB\Command\ListDatabases` command: the `listDatabases` command.
//!
//! Upstream: mongodb/mongodb src/Command/ListDatabases.php src/Operation/ListDatabases.php src/Operation/ListDatabaseNames.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::Manager;

use super::{Check, first_result, pick, run_read_command, to_object};
use crate::exception;
use crate::functions::option;
use crate::model::DatabaseInfo;

/// `MongoDB\Command\ListDatabases`.
#[derive(Debug, Clone)]
pub struct ListDatabasesCommand {
    options: PhpArray,
}

impl ListDatabasesCommand {
    /// `new ListDatabases($options)`.
    pub fn new(options: &PhpArray) -> Result<Self, Thrown> {
        let check = Check(options);
        check.boolean("authorizedDatabases")?;
        check.document("filter")?;
        check.max_time_ms()?;
        check.boolean("nameOnly")?;
        check.session()?;
        Ok(Self {
            options: options.clone(),
        })
    }

    /// `execute($server)`: the `databases` array of the reply.
    pub fn execute(&self, manager: &Manager) -> Result<PhpArray, Thrown> {
        let mut command = PhpArray::from_iter([("listDatabases", Value::Int(1))]);
        if let Some(filter) = option(&self.options, "filter").filter(|filter| filter.is_truthy()) {
            command.insert("filter", to_object(filter));
        }
        for (key, value) in &pick(
            &self.options,
            &["authorizedDatabases", "comment", "maxTimeMS", "nameOnly"],
        ) {
            command.insert(key.clone(), value.clone());
        }
        let cursor = run_read_command(
            manager,
            "admin",
            command,
            &pick(&self.options, &["session"]),
        )?;
        cursor.set_parsed_type_map(TypeMap {
            root: Some(TypeMapEntry::Array),
            document: Some(TypeMapEntry::Array),
            ..TypeMap::default()
        })?;
        match first_result(&cursor)? {
            Some(Value::Array(result)) => match result.get(&Key::from("databases")) {
                Some(Value::Array(databases)) => Ok(databases.clone()),
                _ => Err(not_an_array()),
            },
            _ => Err(not_an_array()),
        }
    }
}

fn not_an_array() -> Thrown {
    exception::unexpected_value("listDatabases command did not return a \"databases\" array")
}

/// `['nameOnly' => $name_only] + $options`.
fn with_name_only(options: &PhpArray, name_only: bool) -> PhpArray {
    let mut merged = PhpArray::from_iter([("nameOnly", Value::Bool(name_only))]);
    for (key, value) in options {
        if *key.bytes() != *b"nameOnly" {
            merged.insert(key.clone(), value.clone());
        }
    }
    merged
}

/// `MongoDB\Operation\ListDatabases`.
#[derive(Debug, Clone)]
pub struct ListDatabases(ListDatabasesCommand);

impl ListDatabases {
    /// `new ListDatabases($options)`.
    pub fn new(options: &PhpArray) -> Result<Self, Thrown> {
        ListDatabasesCommand::new(&with_name_only(options, false)).map(Self)
    }

    /// `execute($server)`: each database's info.
    pub fn execute(&self, manager: &Manager) -> Result<Vec<DatabaseInfo>, Thrown> {
        Ok(self
            .0
            .execute(manager)?
            .values()
            .map(|info| {
                DatabaseInfo::new(match info {
                    Value::Array(info) => info.clone(),
                    _ => PhpArray::new(),
                })
            })
            .collect())
    }
}

/// `MongoDB\Operation\ListDatabaseNames`.
#[derive(Debug, Clone)]
pub struct ListDatabaseNames(ListDatabasesCommand);

impl ListDatabaseNames {
    /// `new ListDatabaseNames($options)`.
    pub fn new(options: &PhpArray) -> Result<Self, Thrown> {
        ListDatabasesCommand::new(&with_name_only(options, true)).map(Self)
    }

    /// `execute($server)`: `array_column($databases, 'name')`.
    pub fn execute(&self, manager: &Manager) -> Result<Vec<Value>, Thrown> {
        Ok(self
            .0
            .execute(manager)?
            .values()
            .filter_map(|info| match info {
                Value::Array(info) => info.get(&Key::from("name")).cloned(),
                _ => None,
            })
            .collect())
    }
}
