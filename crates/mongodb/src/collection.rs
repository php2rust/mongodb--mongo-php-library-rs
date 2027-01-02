//! `MongoDB\Collection`: a collection's CRUD, index and admin operations.
//!
//! Upstream: mongodb/mongodb src/Collection.php

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use php2rs_ext_mongodb::driver::{Manager, ReadConcern, ReadPreference, WriteConcern};

use crate::codec::DocumentCodecObject;
use crate::functions::{
    PipelineArgument, encode_pipeline, get_encrypted_fields_from_server,
    is_last_pipeline_operator_write, option, select_server,
};
use crate::model::{CachingIterator, IndexInfo, ResultCursor, register_classes};
use crate::operation::{
    Aggregate, BulkWrite, Count, CountDocuments, CreateIndexes, CreateSearchIndexes, DeleteMany,
    DeleteOne, Distinct, DropCollection, DropEncryptedCollection, DropIndexes, DropSearchIndex,
    EstimatedDocumentCount, Explain, Explainable, Find, FindOne, FindOneAndDelete,
    FindOneAndReplace, FindOneAndUpdate, InsertMany, InsertOne, ListIndexes, ListSearchIndexes,
    RenameCollection, ReplaceOne, UpdateMany, UpdateOne, UpdateSearchIndex, Watch,
};
use crate::overrides::{CollectionOverrides, Overridden};
use crate::settings::{Settings, aggregate_manager};
use crate::{
    BulkWriteResult, ChangeStream, DeleteResult, InsertManyResult, InsertOneResult, UpdateResult,
    exception,
};

/// The drop of a collection: with its metadata collections when it has
/// `encryptedFields`.
pub fn drop_collection(
    manager: &Manager,
    database_name: &str,
    collection_name: &str,
    auto_encryption_enabled: bool,
    mut options: PhpArray,
) -> Result<(), Thrown> {
    if auto_encryption_enabled
        && option(&options, "encryptedFields").is_none()
        && let Some(fields) =
            get_encrypted_fields_from_server(database_name, collection_name, manager)?
    {
        options.insert("encryptedFields", fields);
    }
    if option(&options, "encryptedFields").is_some() {
        return DropEncryptedCollection::new(database_name, collection_name, &options)?
            .execute(manager);
    }
    DropCollection::new(database_name, collection_name, &options)?.execute(manager)
}

/// `MongoDB\Collection`: a collection's CRUD, index and admin operations.
#[derive(Debug, Clone)]
pub struct Collection {
    manager: Manager,
    database_name: String,
    name: String,
    settings: Settings,
    overrides: Overridden<dyn CollectionOverrides>,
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
            overrides: Overridden::default(),
        })
    }

    /// `class Child extends Collection` with the methods of `overrides` in the
    /// place of the class's own.
    #[must_use]
    pub fn with_overrides(mut self, overrides: impl CollectionOverrides + 'static) -> Self {
        self.overrides = Overridden::<dyn CollectionOverrides>::new(overrides);
        self
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let settings = self.settings.debug_info();
        let mut info = PhpArray::new();
        for (key, value) in &settings {
            info.insert(key.clone(), value.clone());
            // The first entry is `builderEncoder`.
            if info.len() == 1 {
                info.insert("codec", self.settings.codec_value());
                info.insert("collectionName", Value::from(self.name.as_str()));
                info.insert("databaseName", Value::from(self.database_name.as_str()));
                info.insert("manager", self.manager.clone().object());
            }
        }
        info
    }

    /// `aggregate($pipeline, $options)`.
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
        options = self.settings.inherit_read_concern(&options);
        options = self.settings.inherit_codec_or_type_map(&options);
        if has_write_stage {
            options = self.settings.inherit_write_concern(&options);
        }
        let manager = aggregate_manager(&self.manager, has_write_stage, &mut options)?;
        Aggregate::new(&self.database_name, Some(&self.name), &pipeline, &options)?
            .execute(&manager)
    }

    /// `bulkWrite($operations, $options)`.
    pub fn bulk_write(
        &self,
        operations: &PhpArray,
        options: &PhpArray,
    ) -> Result<BulkWriteResult, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.bulk_write(operations, options))
        {
            return answer;
        }
        let mut options = self.settings.inherit_builder_encoder(options);
        options = self.settings.inherit_write_concern(&options);
        options = self.settings.inherit_codec(&options);
        BulkWrite::new(&self.database_name, &self.name, operations, &options)?
            .execute(&self.manager)
    }

    /// `count($filter, $options)` (deprecated upstream).
    pub fn count(&self, filter: &Value, options: &PhpArray) -> Result<i64, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.count(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self.settings.inherit_read_options(options);
        Count::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `countDocuments($filter, $options)`.
    pub fn count_documents(&self, filter: &Value, options: &PhpArray) -> Result<i64, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.count_documents(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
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

        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.create_index(key, options))
        {
            return answer;
        }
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.create_indexes(indexes, options))
        {
            return answer;
        }
        let options = self.settings.inherit_write_concern(options);
        CreateIndexes::new(&self.database_name, &self.name, indexes, &options)?
            .execute(&self.manager)
    }

    /// `createSearchIndex($definition, $options)`: the `name` and `type` of
    /// the index are options.
    pub fn create_search_index(
        &self,
        definition: &Value,
        options: &PhpArray,
    ) -> Result<String, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.create_search_index(definition, options))
        {
            return answer;
        }
        let mut index = PhpArray::from_iter([("definition", definition.clone())]);
        let mut operation_options = options.clone();
        for name in ["name", "type"].map(Key::from) {
            if let Some(value) = operation_options.remove(&name) {
                index.insert(name, value);
            }
        }
        let names =
            self.create_search_indexes(&PhpArray::list([Value::Array(index)]), &operation_options)?;
        Ok(names.into_iter().next().unwrap_or_default())
    }

    /// `createSearchIndexes($indexes, $options)`.
    pub fn create_search_indexes(
        &self,
        indexes: &PhpArray,
        options: &PhpArray,
    ) -> Result<Vec<String>, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.create_search_indexes(indexes, options))
        {
            return answer;
        }
        CreateSearchIndexes::new(&self.database_name, &self.name, indexes, options)?
            .execute(&self.manager)
    }

    /// `deleteMany($filter, $options)`.
    pub fn delete_many(&self, filter: &Value, options: &PhpArray) -> Result<DeleteResult, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.delete_many(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self.settings.inherit_write_concern(options);
        DeleteMany::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `deleteOne($filter, $options)`.
    pub fn delete_one(&self, filter: &Value, options: &PhpArray) -> Result<DeleteResult, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.delete_one(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.distinct(field_name, filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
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
        if let Some(answer) = self.overrides.ask(|overrides| overrides.drop(options)) {
            return answer;
        }
        let options = self.settings.inherit_write_concern(options);
        drop_collection(
            &self.manager,
            &self.database_name,
            &self.name,
            self.settings.auto_encryption_enabled,
            options,
        )
    }

    /// `dropIndex($indexName, $options)`.
    pub fn drop_index(&self, index_name: &str, options: &PhpArray) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.drop_index(index_name, options))
        {
            return answer;
        }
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.drop_indexes(options))
        {
            return answer;
        }
        let options = self.settings.inherit_write_concern(options);
        DropIndexes::new(&self.database_name, &self.name, "*", &options)?.execute(&self.manager)
    }

    /// `dropSearchIndex($name, $options)`.
    pub fn drop_search_index(&self, name: &str, options: &PhpArray) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.drop_search_index(name, options))
        {
            return answer;
        }
        DropSearchIndex::new(&self.database_name, &self.name, name, options)?.execute(&self.manager)
    }

    /// `estimatedDocumentCount($options)`.
    pub fn estimated_document_count(&self, options: &PhpArray) -> Result<i64, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.estimated_document_count(options))
        {
            return answer;
        }
        let options = self.settings.inherit_read_options(options);
        EstimatedDocumentCount::new(&self.database_name, &self.name, &options)?
            .execute(&self.manager)
    }

    /// `explain($explainable, $options)`.
    pub fn explain(
        &self,
        explainable: &dyn Explainable,
        options: &PhpArray,
    ) -> Result<Value, Thrown> {
        let options = self
            .settings
            .inherit_type_map(&self.settings.inherit_read_preference(options));
        Explain::new(&self.database_name, explainable, &options)?.execute(&self.manager)
    }

    /// `find($filter, $options)`.
    pub fn find(&self, filter: &Value, options: &PhpArray) -> Result<ResultCursor, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.find(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self
            .settings
            .inherit_codec_or_type_map(&self.settings.inherit_read_options(options));
        Find::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `findOne($filter, $options)`: the document, or `null`.
    pub fn find_one(&self, filter: &Value, options: &PhpArray) -> Result<Value, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.find_one(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self
            .settings
            .inherit_codec_or_type_map(&self.settings.inherit_read_options(options));
        FindOne::new(&self.database_name, &self.name, filter, &options)?.execute(&self.manager)
    }

    /// `findOneAndDelete($filter, $options)`.
    pub fn find_one_and_delete(&self, filter: &Value, options: &PhpArray) -> Result<Value, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.find_one_and_delete(filter, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self
            .settings
            .inherit_codec_or_type_map(&self.settings.inherit_write_concern(options));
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.find_one_and_replace(filter, replacement, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self
            .settings
            .inherit_codec_or_type_map(&self.settings.inherit_write_concern(options));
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.find_one_and_update(filter, update, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let update = &self.settings.encode(update)?;
        let options = self
            .settings
            .inherit_codec_or_type_map(&self.settings.inherit_write_concern(options));
        FindOneAndUpdate::new(&self.database_name, &self.name, filter, update, &options)?
            .execute(&self.manager)
    }

    /// `getBuilderEncoder()`: an `EncoderObject`.
    pub const fn builder_encoder(&self) -> &Value {
        &self.settings.builder_encoder
    }

    /// `getCodec()`.
    pub fn codec(&self) -> Option<&DocumentCodecObject> {
        self.settings.codec()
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.insert_many(documents, options))
        {
            return answer;
        }
        let options = self
            .settings
            .inherit_codec(&self.settings.inherit_write_concern(options));
        InsertMany::new(&self.database_name, &self.name, documents, &options)?
            .execute(&self.manager)
    }

    /// `insertOne($document, $options)`.
    pub fn insert_one(
        &self,
        document: &Value,
        options: &PhpArray,
    ) -> Result<InsertOneResult, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.insert_one(document, options))
        {
            return answer;
        }
        let options = self
            .settings
            .inherit_codec(&self.settings.inherit_write_concern(options));
        InsertOne::new(&self.database_name, &self.name, document, &options)?.execute(&self.manager)
    }

    /// `listIndexes($options)`.
    pub fn list_indexes(&self, options: &PhpArray) -> Result<Vec<IndexInfo>, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.list_indexes(options))
        {
            return answer;
        }
        ListIndexes::new(&self.database_name, &self.name, options)?.execute(&self.manager)
    }

    /// `listSearchIndexes($options)`.
    pub fn list_search_indexes(&self, options: &PhpArray) -> Result<CachingIterator, Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.list_search_indexes(options))
        {
            return answer;
        }
        let options = self.settings.inherit_type_map(options);
        ListSearchIndexes::new(&self.database_name, &self.name, &options)?.execute(&self.manager)
    }

    /// `rename($toCollectionName, $toDatabaseName, $options)`.
    pub fn rename(
        &self,
        to_collection_name: &str,
        to_database_name: Option<&str>,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.rename(to_collection_name, to_database_name, options))
        {
            return answer;
        }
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.replace_one(filter, replacement, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let options = self
            .settings
            .inherit_codec(&self.settings.inherit_write_concern(options));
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.update_many(filter, update, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let update = &self.settings.encode(update)?;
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
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.update_one(filter, update, options))
        {
            return answer;
        }
        let filter = &self.settings.encode(filter)?;
        let update = &self.settings.encode(update)?;
        let options = self.settings.inherit_write_concern(options);
        UpdateOne::new(&self.database_name, &self.name, filter, update, &options)?
            .execute(&self.manager)
    }

    /// `updateSearchIndex($name, $definition, $options)`.
    pub fn update_search_index(
        &self,
        name: &str,
        definition: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        if let Some(answer) = self
            .overrides
            .ask(|overrides| overrides.update_search_index(name, definition, options))
        {
            return answer;
        }
        UpdateSearchIndex::new(&self.database_name, &self.name, name, definition, options)?
            .execute(&self.manager)
    }

    /// `watch($pipeline, $options)`.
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
            .inherit_codec_or_type_map(&self.settings.inherit_read_options(options));
        let watch = Watch::new(
            &self.manager,
            Some(&self.database_name),
            Some(&self.name),
            &pipeline,
            &options,
        )?;
        watch.execute(select_server(&self.manager, &options)?.manager())
    }

    /// `withOptions($options)`: a copy with other options.
    pub fn with_options(&self, options: &PhpArray) -> Result<Self, Thrown> {
        let mut options = self.settings.inherited(options);
        if options.get(&Key::from("codec")).is_none() {
            options.insert("codec", self.settings.codec_value());
        }
        Self::new(
            self.manager.clone(),
            &self.database_name,
            &self.name,
            &options,
        )
    }
}
