//! `MongoDB\Database`: a database's commands and collections.
//!
//! Upstream: mongodb/mongodb src/Database.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{Cursor, Manager, ReadConcern, ReadPreference, WriteConcern};

use crate::collection::{Collection, Settings};
use crate::exception;
use crate::functions::{is_in_transaction, is_last_pipeline_operator_write, option};
use crate::model::{CollectionInfo, register_classes};
use crate::operation::{
    Aggregate, CreateCollection, DatabaseCommand, DropCollection, DropDatabase,
    ListCollectionNames, ListCollections, RenameCollection,
};

/// `MongoDB\Database`.
#[derive(Debug, Clone)]
pub struct Database {
    manager: Manager,
    name: String,
    settings: Settings,
}

impl Database {
    /// `new Database($manager, $databaseName, $options)`: `readConcern`,
    /// `readPreference`, `typeMap` and `writeConcern` (defaults: the
    /// manager's, and `BSONDocument`s).
    pub fn new(manager: Manager, database_name: &str, options: &PhpArray) -> Result<Self, Thrown> {
        register_classes();
        if database_name.is_empty() || database_name.contains(['.', '\0']) {
            return Err(exception::invalid_argument(format!(
                "$databaseName is invalid: {database_name}"
            )));
        }
        let settings = Settings::from_options(&manager, options, false)?;
        Ok(Self {
            manager,
            name: database_name.to_owned(),
            settings,
        })
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let mut info = PhpArray::from_iter([
            ("databaseName", Value::from(self.name.as_str())),
            ("manager", self.manager.clone().object()),
        ]);
        for (key, value) in &self.settings.debug_info() {
            info.insert(key.clone(), value.clone());
        }
        info
    }

    /// `aggregate($pipeline, $options)`: a database-level aggregation.
    pub fn aggregate(&self, pipeline: &PhpArray, options: &PhpArray) -> Result<Cursor, Thrown> {
        let has_write_stage = is_last_pipeline_operator_write(pipeline)?;
        let mut options = self.settings.inherit_read_preference(options);
        options = self.settings.inherit_read_concern(&options);
        if options
            .get(&Key::from("typeMap"))
            .is_none_or(Value::is_null)
        {
            options.insert("typeMap", Value::Array(self.settings.type_map.clone()));
        }
        if has_write_stage {
            options = self.settings.inherit_write_concern(&options);
        }
        Aggregate::new(&self.name, None, pipeline, &options)?.execute(&self.manager)
    }

    /// `command($command, $options)`.
    pub fn command(&self, command: &Value, options: &PhpArray) -> Result<Cursor, Thrown> {
        let mut options = options.clone();
        if option(&options, "typeMap").is_none() {
            options.insert("typeMap", Value::Array(self.settings.type_map.clone()));
        }
        DatabaseCommand::new(&self.name, command, &options)?.execute(&self.manager)
    }

    /// `createCollection($collectionName, $options)`.
    pub fn create_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        CreateCollection::new(&self.name, collection_name, &options)?.execute(&self.manager)
    }

    /// `drop($options)`.
    pub fn drop(&self, options: &PhpArray) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        DropDatabase::new(&self.name, &options)?.execute(&self.manager)
    }

    /// `dropCollection($collectionName, $options)`.
    pub fn drop_collection(&self, collection_name: &str, options: &PhpArray) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        DropCollection::new(&self.name, collection_name, &options)?.execute(&self.manager)
    }

    /// `getCollection($collectionName, $options)`, also
    /// `$database->$name`.
    pub fn get_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Collection, Thrown> {
        Collection::new(
            self.manager.clone(),
            &self.name,
            collection_name,
            &self.settings.inherited(options),
        )
    }

    /// `selectCollection()`: `getCollection()`.
    pub fn select_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Collection, Thrown> {
        self.get_collection(collection_name, options)
    }

    /// `getDatabaseName()`, also `__toString()`.
    pub fn database_name(&self) -> &str {
        &self.name
    }

    /// `getManager()`.
    pub const fn manager(&self) -> &Manager {
        &self.manager
    }

    /// `getReadConcern()`.
    pub const fn read_concern(&self) -> &ReadConcern {
        &self.settings.read_concern
    }

    /// `getReadPreference()`.
    pub const fn read_preference(&self) -> &ReadPreference {
        &self.settings.read_preference
    }

    /// `getTypeMap()`.
    pub const fn type_map(&self) -> &PhpArray {
        &self.settings.type_map
    }

    /// `getWriteConcern()`.
    pub const fn write_concern(&self) -> &WriteConcern {
        &self.settings.write_concern
    }

    /// `listCollectionNames($options)`.
    pub fn list_collection_names(&self, options: &PhpArray) -> Result<Vec<String>, Thrown> {
        ListCollectionNames::new(&self.name, options)?.execute(&self.manager)
    }

    /// `listCollections($options)`.
    pub fn list_collections(&self, options: &PhpArray) -> Result<Vec<CollectionInfo>, Thrown> {
        ListCollections::new(&self.name, options)?.execute(&self.manager)
    }

    /// `renameCollection($fromCollectionName, $toCollectionName,
    /// $toDatabaseName, $options)`.
    pub fn rename_collection(
        &self,
        from_collection_name: &str,
        to_collection_name: &str,
        to_database_name: Option<&str>,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        RenameCollection::new(
            &self.name,
            from_collection_name,
            to_database_name.unwrap_or(&self.name),
            to_collection_name,
            &options,
        )?
        .execute(&self.manager)
    }

    /// `withOptions($options)`: a copy with other options.
    pub fn with_options(&self, options: &PhpArray) -> Result<Self, Thrown> {
        Self::new(
            self.manager.clone(),
            &self.name,
            &self.settings.inherited(options),
        )
    }
}

impl Database {
    /// Whether an operation's options are in a transaction (and so inherit
    /// no concerns).
    pub fn in_transaction(options: &PhpArray) -> bool {
        is_in_transaction(options)
    }
}
