//! `MongoDB\Collection`: a collection's CRUD, index and admin operations.
//!
//! Upstream: mongodb/mongodb src/Collection.php

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, PhpString, Thrown, Value};
use php2rs_ext_mongodb::driver::{Cursor, Manager, ReadConcern, ReadPreference, WriteConcern};

use crate::functions::{is_in_transaction, is_last_pipeline_operator_write, option};
use crate::model::{BsonArray, BsonDocument, IndexInfo, register_classes};
use crate::operation::{
    Aggregate, Count, CountDocuments, CreateIndexes, DeleteMany, DeleteOne, Distinct,
    DropCollection, DropIndexes, EstimatedDocumentCount, Find, FindOne, FindOneAndDelete,
    FindOneAndReplace, FindOneAndUpdate, InsertMany, InsertOne, ListIndexes, RenameCollection,
    ReplaceOne, UpdateMany, UpdateOne,
};
use crate::{DeleteResult, InsertManyResult, InsertOneResult, UpdateResult, exception};

/// `DEFAULT_TYPE_MAP`: `BSONArray`s, and `BSONDocument`s for documents
/// and the root.
pub fn default_type_map() -> PhpArray {
    PhpArray::from_iter([
        ("array", Value::from(BsonArray::CLASS)),
        ("document", Value::from(BsonDocument::CLASS)),
        ("root", Value::from(BsonDocument::CLASS)),
    ])
}

/// The concerns and type map a database or collection carries, kept as
/// the objects given (so `__debugInfo()` shows the same objects).
#[derive(Debug, Clone)]
pub struct Settings {
    pub(crate) read_concern: ReadConcern,
    pub(crate) read_preference: ReadPreference,
    pub(crate) type_map: PhpArray,
    pub(crate) write_concern: WriteConcern,
    read_concern_object: Value,
    read_preference_object: Value,
    write_concern_object: Value,
    auto_encryption_enabled: bool,
}

/// The option `name` as an object of class `T`, or a type error.
fn object_of<'a, T: PhpObject>(
    options: &'a PhpArray,
    name: &str,
    class: &str,
) -> Result<Option<(&'a T, &'a Value)>, Thrown> {
    match option(options, name) {
        None => Ok(None),
        Some(value @ Value::Object(object)) => object
            .downcast_ref::<T>()
            .map(|typed| Some((typed, value)))
            .ok_or_else(|| exception::invalid_type(&format!("\"{name}\" option"), value, &[class])),
        Some(value) => Err(exception::invalid_type(
            &format!("\"{name}\" option"),
            value,
            &[class],
        )),
    }
}

impl Settings {
    /// The constructor checks of `Database` and `Collection` (`codec` too
    /// for a collection).
    pub(crate) fn from_options(
        manager: &Manager,
        options: &PhpArray,
        with_codec: bool,
    ) -> Result<Self, Thrown> {
        if let Some(encoder) = option(options, "builderEncoder") {
            return Err(exception::invalid_type(
                "\"builderEncoder\" option",
                encoder,
                &["MongoDB\\Codec\\Encoder"],
            ));
        }
        if with_codec && let Some(codec) = option(options, "codec") {
            return Err(exception::invalid_type(
                "\"codec\" option",
                codec,
                &["MongoDB\\Codec\\DocumentCodec"],
            ));
        }
        let read_concern = object_of::<ReadConcern>(options, "readConcern", ReadConcern::CLASS)?;
        let read_preference =
            object_of::<ReadPreference>(options, "readPreference", ReadPreference::CLASS)?;
        let type_map = match option(options, "typeMap") {
            None => default_type_map(),
            Some(Value::Array(type_map)) => type_map.clone(),
            Some(other) => {
                return Err(exception::invalid_type(
                    "\"typeMap\" option",
                    other,
                    &["array"],
                ));
            }
        };
        let write_concern =
            object_of::<WriteConcern>(options, "writeConcern", WriteConcern::CLASS)?;
        let auto_encryption_enabled = match option(options, "autoEncryptionEnabled") {
            None => false,
            Some(Value::Bool(enabled)) => *enabled,
            Some(other) => {
                return Err(exception::invalid_type(
                    "\"autoEncryptionEnabled\" option",
                    other,
                    &["boolean"],
                ));
            }
        };
        let (read_concern, read_concern_object) = read_concern.map_or_else(
            || {
                (
                    manager.read_concern().clone(),
                    manager.read_concern().clone().object(),
                )
            },
            |(typed, value)| (typed.clone(), value.clone()),
        );
        let (read_preference, read_preference_object) = read_preference.map_or_else(
            || {
                (
                    manager.read_preference().clone(),
                    manager.read_preference().clone().object(),
                )
            },
            |(typed, value)| (typed.clone(), value.clone()),
        );
        let (write_concern, write_concern_object) = write_concern.map_or_else(
            || {
                (
                    manager.write_concern().clone(),
                    manager.write_concern().clone().object(),
                )
            },
            |(typed, value)| (typed.clone(), value.clone()),
        );
        Ok(Self {
            read_concern,
            read_preference,
            type_map,
            write_concern,
            read_concern_object,
            read_preference_object,
            write_concern_object,
            auto_encryption_enabled,
        })
    }

    /// The `__debugInfo()` entries.
    pub(crate) fn debug_info(&self) -> PhpArray {
        PhpArray::from_iter([
            ("builderEncoder", Value::Null),
            ("readConcern", self.read_concern_object.clone()),
            ("readPreference", self.read_preference_object.clone()),
            ("typeMap", Value::Array(self.type_map.clone())),
            ("writeConcern", self.write_concern_object.clone()),
        ])
    }

    /// `$options += [...]`: the options a child database or collection
    /// inherits.
    pub(crate) fn inherited(&self, options: &PhpArray) -> PhpArray {
        let mut merged = options.clone();
        for (name, value) in [
            ("readConcern", self.read_concern_object.clone()),
            ("readPreference", self.read_preference_object.clone()),
            ("typeMap", Value::Array(self.type_map.clone())),
            ("writeConcern", self.write_concern_object.clone()),
            (
                "autoEncryptionEnabled",
                Value::Bool(self.auto_encryption_enabled),
            ),
        ] {
            if merged.get(&Key::from(name)).is_none() {
                merged.insert(name, value);
            }
        }
        merged
    }

    /// `inheritReadConcern()`.
    pub(crate) fn inherit_read_concern(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "readConcern").is_none() && !is_in_transaction(&options) {
            options.insert("readConcern", self.read_concern_object.clone());
        }
        options
    }

    /// `inheritReadPreference()`.
    pub(crate) fn inherit_read_preference(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "readPreference").is_none() && !is_in_transaction(&options) {
            options.insert("readPreference", self.read_preference_object.clone());
        }
        options
    }

    /// `inheritReadOptions()`.
    pub(crate) fn inherit_read_options(&self, options: &PhpArray) -> PhpArray {
        self.inherit_read_preference(&self.inherit_read_concern(options))
    }

    /// `inheritWriteOptions()`.
    pub(crate) fn inherit_write_concern(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "writeConcern").is_none() && !is_in_transaction(&options) {
            options.insert("writeConcern", self.write_concern_object.clone());
        }
        options
    }

    /// `inheritTypeMap()` (and `inheritCodecOrTypeMap()`, there being no
    /// codecs).
    pub(crate) fn inherit_type_map(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "typeMap").is_none() && option(&options, "codec").is_none() {
            options.insert("typeMap", Value::Array(self.type_map.clone()));
        }
        options
    }
}

/// `MongoDB\Collection`.
#[derive(Debug, Clone)]
pub struct Collection {
    manager: Manager,
    database_name: String,
    name: String,
    settings: Settings,
}

impl Collection {
    /// `new Collection($manager, $databaseName, $collectionName,
    /// $options)`.
    pub fn new(
        manager: Manager,
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        register_classes();
        if database_name.is_empty() || database_name.contains(['.', '\0']) {
            return Err(exception::invalid_argument(format!(
                "$databaseName is invalid: {database_name}"
            )));
        }
        if collection_name.is_empty() || collection_name.contains('\0') {
            return Err(exception::invalid_argument(format!(
                "$collectionName is invalid: {collection_name}"
            )));
        }
        let settings = Settings::from_options(&manager, options, true)?;
        Ok(Self {
            manager,
            database_name: database_name.to_owned(),
            name: collection_name.to_owned(),
            settings,
        })
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let mut info = PhpArray::from_iter([
            ("codec", Value::Null),
            ("collectionName", Value::from(self.name.as_str())),
            ("databaseName", Value::from(self.database_name.as_str())),
            ("manager", self.manager.clone().object()),
        ]);
        for (key, value) in &self.settings.debug_info() {
            info.insert(key.clone(), value.clone());
        }
        info
    }

    /// `aggregate($pipeline, $options)`.
    pub fn aggregate(&self, pipeline: &PhpArray, options: &PhpArray) -> Result<Cursor, Thrown> {
        let has_write_stage = is_last_pipeline_operator_write(pipeline)?;
        let mut options = self.settings.inherit_read_preference(options);
        options = self.settings.inherit_read_concern(&options);
        options = self.settings.inherit_type_map(&options);
        if has_write_stage {
            options = self.settings.inherit_write_concern(&options);
        }
        Aggregate::new(&self.database_name, Some(&self.name), pipeline, &options)?
            .execute(&self.manager)
    }

    /// `count($filter, $options)` (deprecated upstream).
    pub fn count(&self, filter: &Value, options: &PhpArray) -> Result<i64, Thrown> {
        let options = self.settings.inherit_read_options(options);
        Count::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `countDocuments($filter, $options)`.
    pub fn count_documents(&self, filter: &Value, options: &PhpArray) -> Result<i64, Thrown> {
        let options = self.settings.inherit_read_options(options);
        CountDocuments::new(&self.database_name, &self.name, filter, &options)?
            .execute(&self.manager)
    }

    /// `createIndex($key, $options)`: the index options and the operation
    /// options split, and the index's name.
    pub fn create_index(&self, key: &Value, options: &PhpArray) -> Result<String, Thrown> {
        const OPERATION_OPTIONS: [&str; 5] = [
            "comment",
            "commitQuorum",
            "maxTimeMS",
            "session",
            "writeConcern",
        ];
        let mut index = PhpArray::from_iter([("key", key.clone())]);
        let mut operation_options = PhpArray::new();
        for (name, value) in options {
            if name
                .as_str()
                .and_then(PhpString::to_str)
                .is_some_and(|name| OPERATION_OPTIONS.contains(&name))
            {
                operation_options.insert(name.clone(), value.clone());
            } else if *name.bytes() != *b"key" {
                index.insert(name.clone(), value.clone());
            }
        }
        let names =
            self.create_indexes(&PhpArray::list([Value::Array(index)]), &operation_options)?;
        Ok(names.into_iter().next().unwrap_or_default())
    }

    /// `createIndexes($indexes, $options)`.
    pub fn create_indexes(
        &self,
        indexes: &PhpArray,
        options: &PhpArray,
    ) -> Result<Vec<String>, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        CreateIndexes::new(&self.database_name, &self.name, indexes, &options)?
            .execute(&self.manager)
    }

    /// `deleteMany($filter, $options)`.
    pub fn delete_many(&self, filter: &Value, options: &PhpArray) -> Result<DeleteResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        DeleteMany::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `deleteOne($filter, $options)`.
    pub fn delete_one(&self, filter: &Value, options: &PhpArray) -> Result<DeleteResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        DeleteOne::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `distinct($fieldName, $filter, $options)`.
    pub fn distinct(
        &self,
        field_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<PhpArray, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_read_options(options));
        Distinct::new(
            &self.database_name,
            &self.name,
            field_name,
            filter,
            &options,
        )?
        .execute(&self.manager)
    }

    /// `drop($options)`.
    pub fn drop(&self, options: &PhpArray) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        DropCollection::new(&self.database_name, &self.name, &options)?.execute(&self.manager)
    }

    /// `dropIndex($indexName, $options)`.
    pub fn drop_index(&self, index_name: &str, options: &PhpArray) -> Result<(), Thrown> {
        if index_name == "*" {
            return Err(exception::invalid_argument(
                "dropIndexes() must be used to drop multiple indexes",
            ));
        }
        let options = self.settings.inherit_write_concern(options);
        DropIndexes::new(&self.database_name, &self.name, index_name, &options)?
            .execute(&self.manager)
    }

    /// `dropIndexes($options)`: every index but `_id`'s.
    pub fn drop_indexes(&self, options: &PhpArray) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        DropIndexes::new(&self.database_name, &self.name, "*", &options)?.execute(&self.manager)
    }

    /// `estimatedDocumentCount($options)`.
    pub fn estimated_document_count(&self, options: &PhpArray) -> Result<i64, Thrown> {
        let options = self.settings.inherit_read_options(options);
        EstimatedDocumentCount::new(&self.database_name, &self.name, &options)?
            .execute(&self.manager)
    }

    /// `find($filter, $options)`.
    pub fn find(&self, filter: &Value, options: &PhpArray) -> Result<Cursor, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_read_options(options));
        Find::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `findOne($filter, $options)`: the document, or `null`.
    pub fn find_one(&self, filter: &Value, options: &PhpArray) -> Result<Value, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_read_options(options));
        FindOne::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `findOneAndDelete($filter, $options)`.
    pub fn find_one_and_delete(&self, filter: &Value, options: &PhpArray) -> Result<Value, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_write_concern(options));
        FindOneAndDelete::new(&self.database_name, &self.name, filter, &options)?
            .execute(&self.manager)
    }

    /// `findOneAndReplace($filter, $replacement, $options)`.
    pub fn find_one_and_replace(
        &self,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Result<Value, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_write_concern(options));
        FindOneAndReplace::new(
            &self.database_name,
            &self.name,
            filter,
            replacement,
            &options,
        )?
        .execute(&self.manager)
    }

    /// `findOneAndUpdate($filter, $update, $options)`.
    pub fn find_one_and_update(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<Value, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_write_concern(options));
        FindOneAndUpdate::new(&self.database_name, &self.name, filter, update, &options)?
            .execute(&self.manager)
    }

    /// `getCollectionName()`.
    pub fn collection_name(&self) -> &str {
        &self.name
    }

    /// `getDatabaseName()`.
    pub fn database_name(&self) -> &str {
        &self.database_name
    }

    /// `getManager()`.
    pub const fn manager(&self) -> &Manager {
        &self.manager
    }

    /// `getNamespace()`, also `__toString()`.
    pub fn namespace(&self) -> String {
        format!("{}.{}", self.database_name, self.name)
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

    /// `insertMany($documents, $options)`.
    pub fn insert_many(
        &self,
        documents: &PhpArray,
        options: &PhpArray,
    ) -> Result<InsertManyResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        InsertMany::new(&self.database_name, &self.name, documents, &options)?
            .execute(&self.manager)
    }

    /// `insertOne($document, $options)`.
    pub fn insert_one(
        &self,
        document: &Value,
        options: &PhpArray,
    ) -> Result<InsertOneResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        InsertOne::new(&self.database_name, &self.name, document, &options)?.execute(&self.manager)
    }

    /// `listIndexes($options)`.
    pub fn list_indexes(&self, options: &PhpArray) -> Result<Vec<IndexInfo>, Thrown> {
        ListIndexes::new(&self.database_name, &self.name, options)?.execute(&self.manager)
    }

    /// `rename($toCollectionName, $toDatabaseName, $options)`.
    pub fn rename(
        &self,
        to_collection_name: &str,
        to_database_name: Option<&str>,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let options = self.settings.inherit_write_concern(options);
        RenameCollection::new(
            &self.database_name,
            &self.name,
            to_database_name.unwrap_or(&self.database_name),
            to_collection_name,
            &options,
        )?
        .execute(&self.manager)
    }

    /// `replaceOne($filter, $replacement, $options)`.
    pub fn replace_one(
        &self,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Result<UpdateResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        ReplaceOne::new(
            &self.database_name,
            &self.name,
            filter,
            replacement,
            &options,
        )?
        .execute(&self.manager)
    }

    /// `updateMany($filter, $update, $options)`.
    pub fn update_many(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<UpdateResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        UpdateMany::new(&self.database_name, &self.name, filter, update, &options)?
            .execute(&self.manager)
    }

    /// `updateOne($filter, $update, $options)`.
    pub fn update_one(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<UpdateResult, Thrown> {
        let options = self.settings.inherit_write_concern(options);
        UpdateOne::new(&self.database_name, &self.name, filter, update, &options)?
            .execute(&self.manager)
    }

    /// `withOptions($options)`: a copy with other options.
    pub fn with_options(&self, options: &PhpArray) -> Result<Self, Thrown> {
        Self::new(
            self.manager.clone(),
            &self.database_name,
            &self.name,
            &self.settings.inherited(options),
        )
    }
}
