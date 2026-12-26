//! `MongoDB\Operation\ListCollections` and `ListCollectionNames`, on the
//! `MongoDB\Command\ListCollections` command: the `listCollections`
//! command.
//!
//! Upstream: mongodb/mongodb src/Command/ListCollections.php src/Operation/ListCollections.php src/Operation/ListCollectionNames.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::{TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::Manager;

use super::{Check, pick, run_read_command, to_object};
use crate::functions::option;
use crate::model::CollectionInfo;

/// `MongoDB\Command\ListCollections`: each collection's entry as an
/// array.
#[derive(Debug, Clone)]
pub struct ListCollectionsCommand {
    database_name: String,
    options: PhpArray,
}

impl ListCollectionsCommand {
    /// `new ListCollections($databaseName, $options)`.
    pub fn new(database_name: &str, options: &PhpArray) -> Result<Self, Thrown> {
        let check = Check(options);
        check.boolean("authorizedCollections")?;
        check.document("filter")?;
        check.max_time_ms()?;
        check.boolean("nameOnly")?;
        check.session()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            options: options.clone(),
        })
    }

    /// `execute($server)`: the entries.
    pub fn execute(&self, manager: &Manager) -> Result<Vec<PhpArray>, Thrown> {
        let mut command = PhpArray::from_iter([("listCollections", Value::Int(1))]);
        if let Some(filter) = option(&self.options, "filter").filter(|filter| filter.is_truthy()) {
            command.insert("filter", to_object(filter));
        }
        for (key, value) in &pick(
            &self.options,
            &["authorizedCollections", "comment", "maxTimeMS", "nameOnly"],
        ) {
            command.insert(key.clone(), value.clone());
        }
        let cursor = run_read_command(
            manager,
            &self.database_name,
            command,
            &pick(&self.options, &["session"]),
        )?;
        cursor.set_parsed_type_map(TypeMap {
            root: Some(TypeMapEntry::Array),
            document: Some(TypeMapEntry::Array),
            ..TypeMap::default()
        })?;
        Ok(cursor
            .to_array()?
            .into_iter()
            .map(|entry| match entry {
                Value::Array(entry) => entry,
                _ => PhpArray::new(),
            })
            .collect())
    }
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

/// `MongoDB\Operation\ListCollections`.
#[derive(Debug, Clone)]
pub struct ListCollections(ListCollectionsCommand);

impl ListCollections {
    /// `new ListCollections($databaseName, $options)`.
    pub fn new(database_name: &str, options: &PhpArray) -> Result<Self, Thrown> {
        ListCollectionsCommand::new(database_name, &with_name_only(options, false)).map(Self)
    }

    /// `execute($server)`: each collection's info (read in full, where
    /// upstream gives a `CachingIterator`).
    pub fn execute(&self, manager: &Manager) -> Result<Vec<CollectionInfo>, Thrown> {
        Ok(self
            .0
            .execute(manager)?
            .into_iter()
            .map(CollectionInfo::new)
            .collect())
    }
}

/// `MongoDB\Operation\ListCollectionNames`.
#[derive(Debug, Clone)]
pub struct ListCollectionNames(ListCollectionsCommand);

impl ListCollectionNames {
    /// `new ListCollectionNames($databaseName, $options)`.
    pub fn new(database_name: &str, options: &PhpArray) -> Result<Self, Thrown> {
        ListCollectionsCommand::new(database_name, &with_name_only(options, true)).map(Self)
    }

    /// `execute($server)`: the collection names.
    pub fn execute(&self, manager: &Manager) -> Result<Vec<String>, Thrown> {
        self.0
            .execute(manager)?
            .into_iter()
            .map(|entry| {
                ops::to_string(entry.get(&Key::from("name")).unwrap_or(&Value::Null))
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .collect()
    }
}
