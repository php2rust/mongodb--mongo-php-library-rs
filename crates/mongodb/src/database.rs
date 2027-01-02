//! `MongoDB\Database`: a database's commands and collections.
//!
//! Upstream: mongodb/mongodb src/Database.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{
    ClientEncryption, Cursor, Manager, ReadConcern, ReadPreference, WriteConcern,
};

use crate::collection::{Collection, drop_collection};
use crate::functions::{
    PipelineArgument, encode_pipeline, is_in_transaction, is_last_pipeline_operator_write, option,
    select_server,
};
use crate::gridfs::Bucket;
use crate::model::{CollectionInfo, ResultCursor, register_classes};
use crate::operation::{
    Aggregate, CreateCollection, CreateEncryptedCollection, DatabaseCommand, DropDatabase,
    ListCollectionNames, ListCollections, ModifyCollection, RenameCollection, Watch,
};
use crate::overrides::{DatabaseOverrides, Overridden};
use crate::settings::{Settings, aggregate_manager};
use crate::{ChangeStream, exception};

/// `MongoDB\Database`: a database's commands and collections.
#[derive(Debug, Clone)]
pub struct Database {
    manager: Manager,
    name: String,
    settings: Settings,
    overrides: Overridden<dyn DatabaseOverrides>,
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
            overrides: Overridden::default(),
        })
    }

    /// `class Child extends Database` with the methods of `overrides` in the
    /// place of the class's own.
    #[must_use]
    pub fn with_overrides(mut self, overrides: impl DatabaseOverrides + 'static) -> Self {
        self.overrides = Overridden::<dyn DatabaseOverrides>::new(overrides);
        self
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let mut info = PhpArray::new();
        for (key, value) in &self.settings.debug_info() {
            info.insert(key.clone(), value.clone());
            // The first entry is `builderEncoder`.
            if info.len() == 1 {
                info.insert("databaseName", Value::from(self.name.as_str()));
                info.insert("manager", self.manager.clone().object());
            }
        }
        info
    }

    /// `aggregate($pipeline, $options)`: a database-level aggregation.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "a call gives a temporary value"
    )]
    pub fn aggregate(
        &self,
        pipeline: impl PipelineArgument,
        options: &PhpArray,
    ) -> Result<ResultCursor, Thrown> {
        let pipeline = encode_pipeline(Some(&self.settings.builder_encoder), &pipeline)?;
        let has_write_stage = is_last_pipeline_operator_write(&pipeline)?;
        let mut options = self.settings.inherit_read_preference(options);
        let manager = aggregate_manager(&self.manager, has_write_stage, &mut options)?;
        options = self.settings.inherit_read_concern(&options);
        options = self.settings.default_type_map(&options);
        if has_write_stage {
            options = self.settings.inherit_write_concern(&options);
        }
        Aggregate::new(&self.name, None, &pipeline, &options)?.execute(&manager)
    }

    /// `command($command, $options)`.
    pub fn command(&self, command: &Value, options: &PhpArray) -> Result<Cursor, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.command(command, options))
        {
            return answer;
        }
        let options = self.settings.default_type_map(options);
        DatabaseCommand::new(&self.name, command, &options)?.execute(&self.manager)
    }

    /// `createCollection($collectionName, $options)`.
    pub fn create_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.create_collection(collection_name, options))
        {
            return answer;
        }
        let options = self.settings.inherit_write_concern(options);
        if option(&options, "encryptedFields").is_some() {
            return CreateEncryptedCollection::new(&self.name, collection_name, &options)?
                .execute(&self.manager);
        }
        CreateCollection::new(&self.name, collection_name, &options)?.execute(&self.manager)
    }

    /// `createEncryptedCollection($collectionName, $clientEncryption,
    /// $kmsProvider, $masterKey, $options)`: a collection with new data
    /// keys. Returns the `encryptedFields`.
    pub fn create_encrypted_collection(
        &self,
        collection_name: &str,
        client_encryption: &dyn ClientEncryption,
        kms_provider: &str,
        master_key: Option<&PhpArray>,
        options: &PhpArray,
    ) -> Result<PhpArray, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        let mut operation = CreateEncryptedCollection::new(&self.name, collection_name, &options)?;
        let fields = operation
            .create_data_keys(client_encryption, kms_provider, master_key)
            .map_err(|thrown| exception::create_encrypted_collection(thrown, PhpArray::new()))?;
        match operation.execute(&self.manager) {
            Ok(()) => Ok(fields),
            Err(thrown) => Err(exception::create_encrypted_collection(thrown, fields)),
        }
    }

    /// `drop($options)`.
    pub fn drop(&self, options: &PhpArray) -> Result<(), Thrown> {
        if let Some(answer) = self.overrides.ask(|overrides| overrides.drop(options)) {
            return answer;
        }
        let options = self.settings.inherit_write_concern(options);
        DropDatabase::new(&self.name, &options)?.execute(&self.manager)
    }

    /// `dropCollection($collectionName, $options)`.
    pub fn drop_collection(&self, collection_name: &str, options: &PhpArray) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.drop_collection(collection_name, options))
        {
            return answer;
        }
        drop_collection(
            &self.manager,
            &self.name,
            collection_name,
            self.settings.auto_encryption_enabled,
            self.settings.inherit_write_concern(options),
        )
    }

    /// `getCollection($collectionName, $options)`, also
    /// `$database->$name`.
    pub fn get_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Collection, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.get_collection(collection_name, options))
        {
            return answer;
        }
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

    /// `getGridFSBucket($options)`.
    pub fn get_grid_fs_bucket(&self, options: &PhpArray) -> Result<Bucket, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.get_grid_fs_bucket(options))
        {
            return answer;
        }
        Bucket::new(
            self.manager.clone(),
            &self.name,
            &self.settings.inherited(options),
        )
    }

    /// `selectGridFSBucket($options)`.
    pub fn select_grid_fs_bucket(&self, options: &PhpArray) -> Result<Bucket, Thrown> {
        self.get_grid_fs_bucket(options)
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.list_collection_names(options))
        {
            return answer;
        }
        ListCollectionNames::new(&self.name, options)?.execute(&self.manager)
    }

    /// `listCollections($options)`.
    pub fn list_collections(&self, options: &PhpArray) -> Result<Vec<CollectionInfo>, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.list_collections(options))
        {
            return answer;
        }
        ListCollections::new(&self.name, options)?.execute(&self.manager)
    }

    /// `modifyCollection($collectionName, $collectionOptions, $options)`.
    pub fn modify_collection(
        &self,
        collection_name: &str,
        collection_options: &PhpArray,
        options: &PhpArray,
    ) -> Result<Value, Thrown> {
        if let Some(answer) = self.overrides.ask(|overrides| {
            overrides.modify_collection(collection_name, collection_options, options)
        }) {
            return answer;
        }
        let options = self
            .settings
            .inherit_write_concern(&self.settings.default_type_map(options));
        ModifyCollection::new(&self.name, collection_name, collection_options, &options)?
            .execute(&self.manager)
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
        if let Some(answer) = self.overrides.ask(|overrides| {
            overrides.rename_collection(
                from_collection_name,
                to_collection_name,
                to_database_name,
                options,
            )
        }) {
            return answer;
        }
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

    /// `watch($pipeline, $options)`: the changes in the database.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "a call gives a temporary value"
    )]
    pub fn watch(
        &self,
        pipeline: impl PipelineArgument,
        options: &PhpArray,
    ) -> Result<ChangeStream, Thrown> {
        let pipeline = encode_pipeline(Some(&self.settings.builder_encoder), &pipeline)?;
        let options = self
            .settings
            .default_type_map(&self.settings.inherit_read_options(options));
        let watch = Watch::new(&self.manager, Some(&self.name), None, &pipeline, &options)?;
        watch.execute(select_server(&self.manager, &options)?.manager())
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
