//! `MongoDB\Client`: the entry point, which selects databases and
//! collections on one `Manager`.
//!
//! Upstream: mongodb/mongodb src/Client.php

use php2rs_compatibility_tools::value::error_handler::user_deprecated;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::monitoring::Subscriber;
use php2rs_ext_mongodb::driver::{
    BulkWriteCommand, BulkWriteCommandResult, ClientEncryption, Manager, ReadConcern,
    ReadPreference, Session, WriteConcern,
};

use crate::collection::Collection;
use crate::database::Database;
use crate::functions::{
    PipelineArgument, encode_pipeline, is_in_transaction, option, select_server,
};
use crate::model::{AutoEncryptionOptions, DatabaseInfo, DriverOptions, register_classes};
use crate::operation::{
    ClientBulkWriteCommand, DropDatabase, ListDatabaseNames, ListDatabases, Watch,
};
use crate::overrides::{ClientOverrides, Overridden};
use crate::{ChangeStream, ClientBulkWrite};

/// The argument of [`Client::bulk_write`].
pub trait BulkWriteArgument {
    /// The command with the writes.
    fn command(&self) -> &BulkWriteCommand;
}

impl BulkWriteArgument for &BulkWriteCommand {
    fn command(&self) -> &BulkWriteCommand {
        self
    }
}

impl BulkWriteArgument for &ClientBulkWrite {
    fn command(&self) -> &BulkWriteCommand {
        self.bulk_write_command()
    }
}

/// `MongoDB\Client`: the entry point, which selects databases and collections
/// on one `Manager`.
#[derive(Debug, Clone)]
pub struct Client {
    manager: Manager,
    uri: String,
    driver_options: DriverOptions,
    read_concern: ReadConcern,
    read_preference: ReadPreference,
    write_concern: WriteConcern,
    overrides: Overridden<dyn ClientOverrides>,
}

impl Client {
    /// `Client::DEFAULT_URI`.
    pub const DEFAULT_URI: &'static str = "mongodb://127.0.0.1/";

    /// `new Client($uri, $uriOptions, $driverOptions)`: `builderEncoder`,
    /// `typeMap` (default `BSONDocument`s and `BSONArray`s) and `driver`
    /// driver options.
    pub fn new(
        uri: Option<&str>,
        uri_options: &PhpArray,
        driver_options: &PhpArray,
    ) -> Result<Self, Thrown> {
        register_classes();
        let driver_options = DriverOptions::from_array(driver_options)?;
        let mut manager_options = driver_options.to_array();
        for name in ["builderEncoder", "typeMap"] {
            manager_options.remove(&Key::from(name));
        }
        let manager = Manager::with_driver_options(uri, uri_options, &manager_options)?;
        Ok(Self {
            read_concern: manager.read_concern().clone(),
            read_preference: manager.read_preference().clone(),
            write_concern: manager.write_concern().clone(),
            manager,
            uri: uri.unwrap_or(Self::DEFAULT_URI).to_owned(),
            driver_options,
            overrides: Overridden::default(),
        })
    }

    /// `class Child extends Client` with the methods of `overrides` in the
    /// place of the class's own.
    #[must_use]
    pub fn with_overrides(mut self, overrides: impl ClientOverrides + 'static) -> Self {
        self.overrides = Overridden::<dyn ClientOverrides>::new(overrides);
        self
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        PhpArray::from_iter([
            ("manager", self.manager.clone().object()),
            ("uri", Value::from(self.uri.as_str())),
            (
                "typeMap",
                Value::Array(self.driver_options.type_map().clone()),
            ),
            (
                "builderEncoder",
                self.driver_options.builder_encoder().clone(),
            ),
            ("writeConcern", self.write_concern.clone().object()),
        ])
    }

    /// `__toString()`: the connection string, with a PHP deprecation.
    pub fn to_php_string(&self) -> Result<String, Thrown> {
        user_deprecated(
            "Since mongodb/mongodb 2.6: MongoDB\\Client::__toString() is deprecated and returns the connection string including its credentials. It will be removed in 3.0.",
        )?;
        Ok(self.uri.clone())
    }

    /// The connection string.
    pub fn uri(&self) -> &str {
        &self.uri
    }

    /// `addSubscriber($subscriber)`.
    pub fn add_subscriber(&self, subscriber: Subscriber) -> Result<(), Thrown> {
        self.manager.add_subscriber(subscriber)
    }

    /// `bulkWrite($bulk, $options)`: the writes of a `BulkWriteCommand` or
    /// a `ClientBulkWrite` (MongoDB 8.0).
    #[expect(
        clippy::needless_pass_by_value,
        reason = "a call gives a temporary value"
    )]
    pub fn bulk_write(
        &self,
        bulk: impl BulkWriteArgument,
        options: &PhpArray,
    ) -> Result<BulkWriteCommandResult, Thrown> {
        ClientBulkWriteCommand::new(bulk.command(), &self.inherit_write_concern(options))?
            .execute(&self.manager)
    }

    /// `createClientEncryption($options)`: always an error, as with an
    /// extension that was compiled without libmongocrypt.
    pub fn create_client_encryption(
        &self,
        options: &PhpArray,
    ) -> Result<Box<dyn ClientEncryption>, Thrown> {
        let options = AutoEncryptionOptions::from_array(options)?;
        self.manager.create_client_encryption(&options.to_array())
    }

    /// `dropDatabase($databaseName, $options)`.
    pub fn drop_database(&self, database_name: &str, options: &PhpArray) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.drop_database(database_name, options))
        {
            return answer;
        }
        DropDatabase::new(database_name, &self.inherit_write_concern(options))?
            .execute(&self.manager)
    }

    fn inherit_write_concern(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "writeConcern").is_none() && !is_in_transaction(&options) {
            options.insert("writeConcern", self.write_concern.clone().object());
        }
        options
    }

    /// The options a database or collection inherits.
    fn inherited(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        for (name, value) in [
            (
                "typeMap",
                Value::Array(self.driver_options.type_map().clone()),
            ),
            (
                "builderEncoder",
                self.driver_options.builder_encoder().clone(),
            ),
            (
                "autoEncryptionEnabled",
                Value::Bool(self.driver_options.is_auto_encryption_enabled()),
            ),
        ] {
            if options.get(&Key::from(name)).is_none() {
                options.insert(name, value);
            }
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.get_collection(database_name, collection_name, options))
        {
            return answer;
        }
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.get_database(database_name, options))
        {
            return answer;
        }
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
        self.driver_options.type_map()
    }

    /// `getWriteConcern()`.
    pub const fn write_concern(&self) -> &WriteConcern {
        &self.write_concern
    }

    /// `listDatabaseNames($options)`.
    pub fn list_database_names(&self, options: &PhpArray) -> Result<Vec<Value>, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.list_database_names(options))
        {
            return answer;
        }
        ListDatabaseNames::new(options)?.execute(&self.manager)
    }

    /// `listDatabases($options)`.
    pub fn list_databases(&self, options: &PhpArray) -> Result<Vec<DatabaseInfo>, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.list_databases(options))
        {
            return answer;
        }
        ListDatabases::new(options)?.execute(&self.manager)
    }

    /// `removeSubscriber($subscriber)`.
    pub fn remove_subscriber(&self, subscriber: &Subscriber) -> Result<(), Thrown> {
        self.manager.remove_subscriber(subscriber)
    }

    /// `startSession($options)`.
    pub fn start_session(&self, options: &PhpArray) -> Result<Session, Thrown> {
        self.manager.start_session(options)
    }

    /// `watch($pipeline, $options)`: the changes in the cluster.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "a call gives a temporary value"
    )]
    pub fn watch(
        &self,
        pipeline: impl PipelineArgument,
        options: &PhpArray,
    ) -> Result<ChangeStream, Thrown> {
        let encoder = self.driver_options.builder_encoder();
        let pipeline = encode_pipeline(Some(encoder), &pipeline)?;
        let mut options = options.clone();
        let in_transaction = is_in_transaction(&options);
        for (name, value) in [
            (
                "readPreference",
                (!in_transaction).then(|| self.read_preference.clone().object()),
            ),
            (
                "readConcern",
                (!in_transaction).then(|| self.read_concern.clone().object()),
            ),
            (
                "typeMap",
                Some(Value::Array(self.driver_options.type_map().clone())),
            ),
        ] {
            if option(&options, name).is_none()
                && let Some(value) = value
            {
                options.insert(name, value);
            }
        }
        let watch = Watch::new(&self.manager, None, None, &pipeline, &options)?;
        watch.execute(select_server(&self.manager, &options)?.manager())
    }
}
