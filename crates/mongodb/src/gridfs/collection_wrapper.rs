//! `MongoDB\GridFS\CollectionWrapper`: the files and chunks collections of
//! a bucket.
//!
//! Upstream: mongodb/mongodb src/GridFS/CollectionWrapper.php

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object handle: the bucket and its streams use one wrapper"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpObject, PhpString, Thrown, Value, numeric, ops,
};
use php2rs_ext_mongodb::driver::{Manager, ReadPreference};

use crate::functions::option;
use crate::model::ResultCursor;
use crate::{Collection, UpdateResult};

/// `MongoDB\GridFS\CollectionWrapper`. A clone is the same PHP object.
#[derive(Debug, Clone)]
pub struct CollectionWrapper {
    database_name: String,
    bucket_name: String,
    files: Collection,
    chunks: Collection,
    checked_indexes: Arc<AtomicBool>,
}

/// `[$name => $value]`.
fn one(name: &str, value: Value) -> Value {
    Value::Array(PhpArray::from_iter([(name, value)]))
}

/// `[$name => ['$eq' => $id]]`, so that an ID that looks like an operator
/// is only an ID.
fn equals(name: &str, id: &Value) -> Value {
    one(name, one("$eq", id.clone()))
}

impl CollectionWrapper {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\GridFS\\CollectionWrapper";

    /// `new CollectionWrapper($manager, $databaseName, $bucketName,
    /// $collectionOptions)`.
    pub fn new(
        manager: &Manager,
        database_name: &str,
        bucket_name: &str,
        collection_options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let collection = |name: &str| {
            Collection::new(
                manager.clone(),
                database_name,
                &format!("{bucket_name}.{name}"),
                collection_options,
            )
        };
        Ok(Self {
            files: collection("files")?,
            chunks: collection("chunks")?,
            database_name: database_name.to_owned(),
            bucket_name: bucket_name.to_owned(),
            checked_indexes: Arc::default(),
        })
    }

    /// The wrapper with other collections.
    pub(super) fn with_collections(mut self, files: Collection, chunks: Collection) -> Self {
        self.files = files;
        self.chunks = chunks;
        self
    }

    /// `deleteChunksByFilesId($id)`.
    pub fn delete_chunks_by_files_id(&self, id: &Value) -> Result<(), Thrown> {
        self.chunks
            .delete_many(&equals("files_id", id), &PhpArray::new())?;
        Ok(())
    }

    /// `deleteFileAndChunksByFilename($filename)`: how many files.
    pub fn delete_file_and_chunks_by_filename(&self, filename: &PhpString) -> Result<i64, Thrown> {
        let files = self.find_files(
            &one("filename", Value::String(filename.clone())),
            &php_array! {
                "typeMap" => php_array! { "root" => "array" },
                "projection" => php_array! { "_id" => 1 },
            },
        )?;
        let id = Key::from("_id");
        let files = files.to_array()?;
        let ids = PhpArray::list(files.iter().filter_map(|file| match file {
            Value::Array(file) => file.get(&id).cloned(),
            _ => None,
        }));
        let ids = one("$in", Value::Array(ids));
        let deleted = self
            .files
            .delete_many(&one("_id", ids.clone()), &PhpArray::new())?
            .deleted_count()?;
        self.chunks
            .delete_many(&one("files_id", ids), &PhpArray::new())?;
        Ok(deleted)
    }

    /// `deleteFileAndChunksById($id)`: how many files, `None` when the
    /// write was not acknowledged.
    pub fn delete_file_and_chunks_by_id(&self, id: &Value) -> Result<Option<i64>, Thrown> {
        let result = self
            .files
            .delete_one(&equals("_id", id), &PhpArray::new())?;
        self.delete_chunks_by_files_id(id)?;
        result
            .is_acknowledged()
            .then(|| result.deleted_count())
            .transpose()
    }

    /// `dropCollections()`.
    pub fn drop_collections(&self) -> Result<(), Thrown> {
        let options = php_array! { "typeMap" => PhpArray::new() };
        self.files.drop(&options)?;
        self.chunks.drop(&options)
    }

    /// `findChunksByFileId($id, $fromChunk)`.
    pub fn find_chunks_by_file_id(
        &self,
        id: &Value,
        from_chunk: i64,
    ) -> Result<ResultCursor, Thrown> {
        let mut filter = PhpArray::from_iter([("files_id", one("$eq", id.clone()))]);
        if from_chunk > 0 {
            filter.insert("n", one("$gte", Value::Int(from_chunk)));
        }
        self.chunks.find(
            &Value::Array(filter),
            &php_array! {
                "sort" => php_array! { "n" => 1 },
                "typeMap" => php_array! { "root" => "stdClass" },
            },
        )
    }

    /// `findFileByFilenameAndRevision($filename, $revision)`: null when
    /// there is none.
    pub fn find_file_by_filename_and_revision(
        &self,
        filename: &PhpString,
        revision: i64,
    ) -> Result<Value, Thrown> {
        let (skip, sort_order) = if revision < 0 {
            (-(revision + 1), -1)
        } else {
            (revision, 1)
        };
        self.files.find_one(
            &one("filename", Value::String(filename.clone())),
            &php_array! {
                "skip" => skip,
                "sort" => php_array! { "uploadDate" => sort_order },
                "typeMap" => php_array! { "root" => "stdClass" },
            },
        )
    }

    /// `findFileById($id)`: null when there is none.
    pub fn find_file_by_id(&self, id: &Value) -> Result<Value, Thrown> {
        self.files.find_one(
            &equals("_id", id),
            &php_array! { "typeMap" => php_array! { "root" => "stdClass" } },
        )
    }

    /// `findFiles($filter, $options)`.
    pub fn find_files(&self, filter: &Value, options: &PhpArray) -> Result<ResultCursor, Thrown> {
        self.files.find(filter, options)
    }

    /// `findOneFile($filter, $options)`.
    pub fn find_one_file(&self, filter: &Value, options: &PhpArray) -> Result<Value, Thrown> {
        self.files.find_one(filter, options)
    }

    /// `getBucketName()`.
    pub fn bucket_name(&self) -> &str {
        &self.bucket_name
    }

    /// `getChunksCollection()`.
    pub const fn chunks_collection(&self) -> &Collection {
        &self.chunks
    }

    /// `getDatabaseName()`.
    pub fn database_name(&self) -> &str {
        &self.database_name
    }

    /// `getFilesCollection()`.
    pub const fn files_collection(&self) -> &Collection {
        &self.files
    }

    /// `insertChunk($chunk)`.
    pub fn insert_chunk(&self, chunk: &Value) -> Result<(), Thrown> {
        self.ensure_indexes()?;
        self.chunks.insert_one(chunk, &PhpArray::new())?;
        Ok(())
    }

    /// `insertFile($file)`.
    pub fn insert_file(&self, file: &Value) -> Result<(), Thrown> {
        self.ensure_indexes()?;
        self.files.insert_one(file, &PhpArray::new())?;
        Ok(())
    }

    /// `updateFilenameForFilename($filename, $newFilename)`: how many files
    /// had the name.
    pub fn update_filename_for_filename(
        &self,
        filename: &PhpString,
        new_filename: &PhpString,
    ) -> Result<i64, Thrown> {
        self.files
            .update_many(
                &one("filename", Value::String(filename.clone())),
                &one("$set", one("filename", Value::String(new_filename.clone()))),
                &PhpArray::new(),
            )?
            .matched_count()
    }

    /// `updateFilenameForId($id, $filename)`.
    pub fn update_filename_for_id(
        &self,
        id: &Value,
        filename: &PhpString,
    ) -> Result<UpdateResult, Thrown> {
        self.files.update_one(
            &equals("_id", id),
            &one("$set", one("filename", Value::String(filename.clone()))),
            &PhpArray::new(),
        )
    }

    /// `ensureChunksIndex()`.
    fn ensure_chunks_index(&self) -> Result<(), Thrown> {
        let expected = php_array! { "files_id" => 1, "n" => 1 };
        for index in self.chunks.list_indexes(&PhpArray::new())? {
            if index.is_unique() && index_keys_match(&expected, &index.key()) {
                return Ok(());
            }
        }
        self.chunks
            .create_index(&Value::Array(expected), &php_array! { "unique" => true })?;
        Ok(())
    }

    /// `ensureFilesIndex()`.
    fn ensure_files_index(&self) -> Result<(), Thrown> {
        let expected = php_array! { "filename" => 1, "uploadDate" => 1 };
        for index in self.files.list_indexes(&PhpArray::new())? {
            if index_keys_match(&expected, &index.key()) {
                return Ok(());
            }
        }
        self.files
            .create_index(&Value::Array(expected), &PhpArray::new())?;
        Ok(())
    }

    /// `ensureIndexes()`: creates the indexes before the first write to an
    /// empty bucket. Checked once.
    fn ensure_indexes(&self) -> Result<(), Thrown> {
        if self.checked_indexes.swap(true, Ordering::Relaxed)
            || !self.is_files_collection_empty()?
        {
            return Ok(());
        }
        self.ensure_files_index()?;
        self.ensure_chunks_index()
    }

    /// `isFilesCollectionEmpty()`.
    fn is_files_collection_empty(&self) -> Result<bool, Thrown> {
        let primary = ReadPreference::new(ReadPreference::PRIMARY)?;
        let file = self.files.find_one(
            &Value::Array(PhpArray::new()),
            &php_array! {
                "readPreference" => primary.object(),
                "projection" => php_array! { "_id" => 1 },
                "typeMap" => PhpArray::new(),
            },
        )?;
        Ok(file.is_null())
    }

    /// The wrapper as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }

    /// The wrapper in the option `name` of a stream context.
    pub(super) fn of_context(context: &PhpArray) -> Option<&Self> {
        option(context, "collectionWrapper")?
            .as_object()?
            .downcast_ref()
    }
}

/// `is_numeric($value)`.
fn is_numeric(value: &Value) -> bool {
    match value {
        Value::Int(_) | Value::Float(_) => true,
        Value::String(text) => numeric::is_numeric(text),
        _ => false,
    }
}

/// `indexKeysMatch()`: whether the keys and their order are the same, with
/// the directions compared as integers, because some drivers create them as
/// floats. A direction that is not numeric (a text index) never matches.
fn index_keys_match(expected: &PhpArray, actual: &PhpArray) -> bool {
    expected.len() == actual.len()
        && expected
            .iter()
            .zip(actual)
            .all(|((expected_key, expected), (actual_key, actual))| {
                expected_key == actual_key
                    && is_numeric(actual)
                    && ops::to_int(expected) == ops::to_int(actual)
            })
}

impl PhpObject for CollectionWrapper {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}
