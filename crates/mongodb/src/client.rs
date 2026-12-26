//! `MongoDB\Client`: the entry point, which selects databases and
//! collections on one `Manager`.
//!
//! Upstream: mongodb/mongodb src/Client.php src/Model/DriverOptions.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{Manager, ReadConcern, ReadPreference, Session, WriteConcern};
use php2rs_ext_mongodb::exception as driver_exception;

use crate::collection::{Collection, default_type_map};
use crate::database::Database;
use crate::exception;
use crate::functions::{is_in_transaction, option};
use crate::model::{DatabaseInfo, register_classes};
use crate::operation::{DropDatabase, ListDatabaseNames, ListDatabases};

/// `MongoDB\Client`.
#[derive(Debug, Clone)]
pub struct Client {
    manager: Manager,
    uri: String,
    type_map: PhpArray,
    read_concern: ReadConcern,
    read_preference: ReadPreference,
    write_concern: WriteConcern,
}

/// `DriverOptions::fromArray()`: the checks of the driver options.
fn check_driver_options(driver_options: &PhpArray) -> Result<PhpArray, Thrown> {
    let type_map = match driver_options.get(&Key::from("typeMap")) {
        None => default_type_map(),
        Some(Value::Array(type_map)) => type_map.clone(),
        Some(other) => {
            return Err(exception::invalid_type(
                "\"typeMap\" driver option",
                other,
                &["array"],
            ));
        }
    };
    if let Some(encoder) = option(driver_options, "builderEncoder") {
        return Err(exception::invalid_type(
            "\"builderEncoder\" option",
            encoder,
            &["MongoDB\\Codec\\Encoder"],
        ));
    }
    for name in ["autoEncryption", "driver"] {
        if let Some(value) = option(driver_options, name)
            && !matches!(value, Value::Array(_))
        {
            return Err(exception::invalid_type(
                &format!("\"{name}\" driver option"),
                value,
                &["array"],
            ));
        }
    }
    if let Some(Value::Array(auto_encryption)) = option(driver_options, "autoEncryption")
        && !auto_encryption.is_empty()
    {
        return Err(exception::invalid_argument(
            "Automatic encryption is not supported by this port",
        ));
    }
    if let Some(Value::Array(driver)) = option(driver_options, "driver") {
        for name in ["name", "version"] {
            if let Some(value) = option(driver, name)
                && !matches!(value, Value::String(_))
            {
                return Err(exception::invalid_type(
                    &format!("\"{name}\" handshake option"),
                    value,
                    &["string"],
                ));
            }
        }
        // The platform is checked by the extension's `Manager`.
        if let Some(value) = option(driver, "platform")
            && !matches!(value, Value::String(_))
        {
            return Err(driver_exception::invalid_argument(format!(
                "Expected \"platform\" handshake option to be string, {} given",
                value.debug_type()
            )));
        }
    }
    Ok(type_map)
}

impl Client {
    /// `Client::DEFAULT_URI`.
    pub const DEFAULT_URI: &'static str = "mongodb://127.0.0.1/";

    /// `new Client($uri, $uriOptions, $driverOptions)`: `typeMap` (default
    /// `BSONDocument`s and `BSONArray`s) and `driver` driver options.
    pub fn new(
        uri: Option<&str>,
        uri_options: &PhpArray,
        driver_options: &PhpArray,
    ) -> Result<Self, Thrown> {
        register_classes();
        let type_map = check_driver_options(driver_options)?;
        let uri = uri.unwrap_or(Self::DEFAULT_URI).to_owned();
        let manager = Manager::new(Some(&uri), uri_options)?;
        Ok(Self {
            read_concern: manager.read_concern().clone(),
            read_preference: manager.read_preference().clone(),
            write_concern: manager.write_concern().clone(),
            manager,
            uri,
            type_map,
        })
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        PhpArray::from_iter([
            ("manager", self.manager.clone().object()),
            ("uri", Value::from(self.uri.as_str())),
            ("typeMap", Value::Array(self.type_map.clone())),
            ("writeConcern", self.write_concern.clone().object()),
        ])
    }

    /// `__toString()` (deprecated upstream): the connection string.
    pub fn uri(&self) -> &str {
        &self.uri
    }

    /// `dropDatabase($databaseName, $options)`.
    pub fn drop_database(&self, database_name: &str, options: &PhpArray) -> Result<(), Thrown> {
        let mut options = options.clone();
        if option(&options, "writeConcern").is_none() && !is_in_transaction(&options) {
            options.insert("writeConcern", self.write_concern.clone().object());
        }
        DropDatabase::new(database_name, &options)?.execute(&self.manager)
    }

    /// The options a database or collection inherits.
    fn inherited(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if options.get(&Key::from("typeMap")).is_none() {
            options.insert("typeMap", Value::Array(self.type_map.clone()));
        }
        if options.get(&Key::from("autoEncryptionEnabled")).is_none() {
            options.insert("autoEncryptionEnabled", Value::Bool(false));
        }
        options
    }

    /// `getCollection($databaseName, $collectionName, $options)`.
    pub fn get_collection(
        &self,
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Collection, Thrown> {
        Collection::new(
            self.manager.clone(),
            database_name,
            collection_name,
            &self.inherited(options),
        )
    }

    /// `getDatabase($databaseName, $options)`, also `$client->$name`.
    pub fn get_database(
        &self,
        database_name: &str,
        options: &PhpArray,
    ) -> Result<Database, Thrown> {
        Database::new(
            self.manager.clone(),
            database_name,
            &self.inherited(options),
        )
    }

    /// `selectCollection()`: `getCollection()`.
    pub fn select_collection(
        &self,
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Collection, Thrown> {
        self.get_collection(database_name, collection_name, options)
    }

    /// `selectDatabase()`: `getDatabase()`.
    pub fn select_database(
        &self,
        database_name: &str,
        options: &PhpArray,
    ) -> Result<Database, Thrown> {
        self.get_database(database_name, options)
    }

    /// `getManager()`.
    pub const fn manager(&self) -> &Manager {
        &self.manager
    }

    /// `getReadConcern()`.
    pub const fn read_concern(&self) -> &ReadConcern {
        &self.read_concern
    }

    /// `getReadPreference()`.
    pub const fn read_preference(&self) -> &ReadPreference {
        &self.read_preference
    }

    /// `getTypeMap()`.
    pub const fn type_map(&self) -> &PhpArray {
        &self.type_map
    }

    /// `getWriteConcern()`.
    pub const fn write_concern(&self) -> &WriteConcern {
        &self.write_concern
    }

    /// `listDatabaseNames($options)`.
    pub fn list_database_names(&self, options: &PhpArray) -> Result<Vec<Value>, Thrown> {
        ListDatabaseNames::new(options)?.execute(&self.manager)
    }

    /// `listDatabases($options)`.
    pub fn list_databases(&self, options: &PhpArray) -> Result<Vec<DatabaseInfo>, Thrown> {
        ListDatabases::new(options)?.execute(&self.manager)
    }

    /// `startSession($options)`.
    pub fn start_session(&self, options: &PhpArray) -> Result<Session, Thrown> {
        self.manager.start_session(options)
    }
}
