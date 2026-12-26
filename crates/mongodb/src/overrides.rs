//! The child classes of `MongoDB\Client`, `Database` and `Collection`: PHP
//! code can extend these classes and override their methods.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "the clones of a client, database or collection are one PHP object"
)]

use std::fmt::Debug;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Cursor;

use crate::gridfs::Bucket;
use crate::model::{CachingIterator, CollectionInfo, DatabaseInfo, IndexInfo, ResultCursor};
use crate::{
    BulkWriteResult, Collection, Database, DeleteResult, InsertManyResult, InsertOneResult,
    UpdateResult,
};

/// The overridden methods of an object, if its class is a child class.
#[derive(Debug)]
pub struct Overridden<T: ?Sized>(Option<Arc<T>>);

impl<T: ?Sized> Default for Overridden<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: ?Sized> Clone for Overridden<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: ?Sized> Overridden<T> {
    /// The answer of the child class's method, if it has one.
    pub(crate) fn ask<A>(&self, method: impl FnOnce(&T) -> Option<A>) -> Option<A> {
        self.0.as_deref().and_then(method)
    }
}

impl Overridden<dyn ClientOverrides> {
    pub(crate) fn new(overrides: impl ClientOverrides + 'static) -> Self {
        Self(Some(Arc::new(overrides)))
    }
}

impl Overridden<dyn DatabaseOverrides> {
    pub(crate) fn new(overrides: impl DatabaseOverrides + 'static) -> Self {
        Self(Some(Arc::new(overrides)))
    }
}

impl Overridden<dyn CollectionOverrides> {
    pub(crate) fn new(overrides: impl CollectionOverrides + 'static) -> Self {
        Self(Some(Arc::new(overrides)))
    }
}

/// The methods of a child class of `MongoDB\Collection`. A method that answers
/// `None` is not overridden.
#[expect(
    unused_variables,
    reason = "the methods that a child class does not override"
)]
pub trait CollectionOverrides: Debug + Send + Sync {
    /// `bulkWrite()`.
    fn bulk_write(
        &self,
        operations: &PhpArray,
        options: &PhpArray,
    ) -> Option<Result<BulkWriteResult, Thrown>> {
        None
    }

    /// `count()`.
    fn count(&self, filter: &Value, options: &PhpArray) -> Option<Result<i64, Thrown>> {
        None
    }

    /// `countDocuments()`.
    fn count_documents(&self, filter: &Value, options: &PhpArray) -> Option<Result<i64, Thrown>> {
        None
    }

    /// `createIndex()`.
    fn create_index(&self, key: &Value, options: &PhpArray) -> Option<Result<String, Thrown>> {
        None
    }

    /// `createIndexes()`.
    fn create_indexes(
        &self,
        indexes: &PhpArray,
        options: &PhpArray,
    ) -> Option<Result<Vec<String>, Thrown>> {
        None
    }

    /// `createSearchIndex()`.
    fn create_search_index(
        &self,
        definition: &Value,
        options: &PhpArray,
    ) -> Option<Result<String, Thrown>> {
        None
    }

    /// `createSearchIndexes()`.
    fn create_search_indexes(
        &self,
        indexes: &PhpArray,
        options: &PhpArray,
    ) -> Option<Result<Vec<String>, Thrown>> {
        None
    }

    /// `deleteMany()`.
    fn delete_many(
        &self,
        filter: &Value,
        options: &PhpArray,
    ) -> Option<Result<DeleteResult, Thrown>> {
        None
    }

    /// `deleteOne()`.
    fn delete_one(
        &self,
        filter: &Value,
        options: &PhpArray,
    ) -> Option<Result<DeleteResult, Thrown>> {
        None
    }

    /// `distinct()`.
    fn distinct(
        &self,
        field_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Option<Result<PhpArray, Thrown>> {
        None
    }

    /// `drop()`.
    fn drop(&self, options: &PhpArray) -> Option<Result<(), Thrown>> {
        None
    }

    /// `dropIndex()`.
    fn drop_index(&self, index_name: &str, options: &PhpArray) -> Option<Result<(), Thrown>> {
        None
    }

    /// `dropIndexes()`.
    fn drop_indexes(&self, options: &PhpArray) -> Option<Result<(), Thrown>> {
        None
    }

    /// `dropSearchIndex()`.
    fn drop_search_index(&self, name: &str, options: &PhpArray) -> Option<Result<(), Thrown>> {
        None
    }

    /// `estimatedDocumentCount()`.
    fn estimated_document_count(&self, options: &PhpArray) -> Option<Result<i64, Thrown>> {
        None
    }

    /// `find()`.
    fn find(&self, filter: &Value, options: &PhpArray) -> Option<Result<ResultCursor, Thrown>> {
        None
    }

    /// `findOne()`.
    fn find_one(&self, filter: &Value, options: &PhpArray) -> Option<Result<Value, Thrown>> {
        None
    }

    /// `findOneAndDelete()`.
    fn find_one_and_delete(
        &self,
        filter: &Value,
        options: &PhpArray,
    ) -> Option<Result<Value, Thrown>> {
        None
    }

    /// `findOneAndReplace()`.
    fn find_one_and_replace(
        &self,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Option<Result<Value, Thrown>> {
        None
    }

    /// `findOneAndUpdate()`.
    fn find_one_and_update(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Option<Result<Value, Thrown>> {
        None
    }

    /// `insertMany()`.
    fn insert_many(
        &self,
        documents: &PhpArray,
        options: &PhpArray,
    ) -> Option<Result<InsertManyResult, Thrown>> {
        None
    }

    /// `insertOne()`.
    fn insert_one(
        &self,
        document: &Value,
        options: &PhpArray,
    ) -> Option<Result<InsertOneResult, Thrown>> {
        None
    }

    /// `listIndexes()`.
    fn list_indexes(&self, options: &PhpArray) -> Option<Result<Vec<IndexInfo>, Thrown>> {
        None
    }

    /// `listSearchIndexes()`.
    fn list_search_indexes(&self, options: &PhpArray) -> Option<Result<CachingIterator, Thrown>> {
        None
    }

    /// `rename()`.
    fn rename(
        &self,
        to_collection_name: &str,
        to_database_name: Option<&str>,
        options: &PhpArray,
    ) -> Option<Result<(), Thrown>> {
        None
    }

    /// `replaceOne()`.
    fn replace_one(
        &self,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Option<Result<UpdateResult, Thrown>> {
        None
    }

    /// `updateMany()`.
    fn update_many(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Option<Result<UpdateResult, Thrown>> {
        None
    }

    /// `updateOne()`.
    fn update_one(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Option<Result<UpdateResult, Thrown>> {
        None
    }

    /// `updateSearchIndex()`.
    fn update_search_index(
        &self,
        name: &str,
        definition: &Value,
        options: &PhpArray,
    ) -> Option<Result<(), Thrown>> {
        None
    }
}

/// The methods of a child class of `MongoDB\Database`. A method that answers
/// `None` is not overridden.
#[expect(
    unused_variables,
    reason = "the methods that a child class does not override"
)]
pub trait DatabaseOverrides: Debug + Send + Sync {
    /// `command()`.
    fn command(&self, command: &Value, options: &PhpArray) -> Option<Result<Cursor, Thrown>> {
        None
    }

    /// `createCollection()`.
    fn create_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Option<Result<(), Thrown>> {
        None
    }

    /// `drop()`.
    fn drop(&self, options: &PhpArray) -> Option<Result<(), Thrown>> {
        None
    }

    /// `dropCollection()`.
    fn drop_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Option<Result<(), Thrown>> {
        None
    }

    /// `getCollection()`.
    fn get_collection(
        &self,
        collection_name: &str,
        options: &PhpArray,
    ) -> Option<Result<Collection, Thrown>> {
        None
    }

    /// `getGridFSBucket()`.
    fn get_grid_fs_bucket(&self, options: &PhpArray) -> Option<Result<Bucket, Thrown>> {
        None
    }

    /// `listCollectionNames()`.
    fn list_collection_names(&self, options: &PhpArray) -> Option<Result<Vec<String>, Thrown>> {
        None
    }

    /// `listCollections()`.
    fn list_collections(&self, options: &PhpArray) -> Option<Result<Vec<CollectionInfo>, Thrown>> {
        None
    }

    /// `modifyCollection()`.
    fn modify_collection(
        &self,
        collection_name: &str,
        collection_options: &PhpArray,
        options: &PhpArray,
    ) -> Option<Result<Value, Thrown>> {
        None
    }

    /// `renameCollection()`.
    fn rename_collection(
        &self,
        from_collection_name: &str,
        to_collection_name: &str,
        to_database_name: Option<&str>,
        options: &PhpArray,
    ) -> Option<Result<(), Thrown>> {
        None
    }
}

/// The methods of a child class of `MongoDB\Client`. A method that answers
/// `None` is not overridden.
#[expect(
    unused_variables,
    reason = "the methods that a child class does not override"
)]
pub trait ClientOverrides: Debug + Send + Sync {
    /// `dropDatabase()`.
    fn drop_database(&self, database_name: &str, options: &PhpArray) -> Option<Result<(), Thrown>> {
        None
    }

    /// `getCollection()`.
    fn get_collection(
        &self,
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Option<Result<Collection, Thrown>> {
        None
    }

    /// `getDatabase()`.
    fn get_database(
        &self,
        database_name: &str,
        options: &PhpArray,
    ) -> Option<Result<Database, Thrown>> {
        None
    }

    /// `listDatabaseNames()`.
    fn list_database_names(&self, options: &PhpArray) -> Option<Result<Vec<Value>, Thrown>> {
        None
    }

    /// `listDatabases()`.
    fn list_databases(&self, options: &PhpArray) -> Option<Result<Vec<DatabaseInfo>, Thrown>> {
        None
    }
}
