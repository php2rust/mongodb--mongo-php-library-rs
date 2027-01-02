//! `MongoDB\GridFS\Bucket`: the public API of `GridFS`.
//!
//! Upstream: mongodb/mongodb src/GridFS/Bucket.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::error_handler::silence;
use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::stream::{
    Resource, StreamError, fclose, fopen_with_context, stream_context_create,
    stream_copy_to_stream, stream_get_meta_data,
};
use php2rs_compatibility_tools::value::stream_wrapper::stream_get_wrappers;
use php2rs_compatibility_tools::value::url::urlencode;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::Document;
use php2rs_ext_mongodb::driver::{Manager, ReadConcern, ReadPreference, WriteConcern};

use super::stream_wrapper::{is_read_mode, is_write_mode, path_part};
use super::writable_stream::chunk_size_option;
use super::{CollectionWrapper, DEFAULT_CHUNK_SIZE_BYTES, StreamWrapper, exception as gridfs};
use crate::functions::{apply_type_map_to_document, option};
use crate::model::ResultCursor;
use crate::settings::Settings;
use crate::{Collection, exception};

const DEFAULT_BUCKET_NAME: &str = "fs";
const STREAM_WRAPPER_PROTOCOL: &str = "gridfs";

/// `MongoDB\GridFS\Bucket`: the public API of `GridFS`.
///
/// Its streams are PHP streams: use them with the functions of
/// [`php2rs_compatibility_tools::value::stream`].
#[derive(Debug, Clone)]
#[expect(clippy::struct_field_names, reason = "the name in PHP and in MongoDB")]
pub struct Bucket {
    manager: Manager,
    database_name: String,
    bucket_name: String,
    chunk_size_bytes: i64,
    settings: Settings,
    collection_wrapper: CollectionWrapper,
}

/// The options of `options` in `names`, in their order.
fn only(options: &PhpArray, names: &[&str]) -> PhpArray {
    options
        .iter()
        .filter(|(key, _)| names.iter().any(|name| **key == Key::from(*name)))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// `is_resource($value) && get_resource_type($value) == 'stream'`: the
/// stream, or a type error that names `name`.
fn stream_argument<'a>(name: &str, value: &'a Value) -> Result<&'a Resource, Thrown> {
    match value {
        Value::Resource(stream) if stream.resource_type() == "stream" => Ok(stream),
        _ => Err(exception::invalid_type(name, value, &["resource"])),
    }
}

/// `$options['revision']`, by default the last one.
fn revision(options: &PhpArray) -> i64 {
    options.get(&Key::from("revision")).map_or(-1, ops::to_int)
}

/// `fopen($path, $mode, false, $context)`.
fn open(path: &str, mode: &str, context: PhpArray) -> Result<Resource, Thrown> {
    register_stream_wrapper()?;
    let context = stream_context_create(&php_array! { "gridfs" => context })?;
    match fopen_with_context(path.as_bytes(), mode.as_bytes(), Some(&context)) {
        Ok(Some(stream)) => Ok(stream),
        // PHP gives `false` here: another wrapper took the protocol.
        Ok(None) | Err(StreamError::Unsupported(_)) => {
            Err(exception::runtime(format!("Failed to open stream: {path}")))
        }
        Err(StreamError::Thrown(thrown)) => Err(thrown),
    }
}

/// `registerStreamWrapper()`: the registration belongs to the thread, so a
/// bucket that went to another thread registers it there.
fn register_stream_wrapper() -> Result<(), Thrown> {
    if stream_get_wrappers()
        .iter()
        .any(|name| name == STREAM_WRAPPER_PROTOCOL)
    {
        return Ok(());
    }
    StreamWrapper::register(STREAM_WRAPPER_PROTOCOL)
}

fn encoded(text: &[u8]) -> String {
    String::from_utf8_lossy(&urlencode(text)).into_owned()
}

impl Bucket {
    /// `new Bucket($manager, $databaseName, $options)`: options
    /// `bucketName` ("fs"), `chunkSizeBytes` (261120), `codec`,
    /// `readConcern`, `readPreference`, `typeMap` and `writeConcern`.
    pub fn new(manager: Manager, database_name: &str, options: &PhpArray) -> Result<Self, Thrown> {
        let bucket_name = match options.get(&Key::from("bucketName")) {
            None => DEFAULT_BUCKET_NAME.to_owned(),
            Some(Value::String(name)) => name.to_string_lossy().into_owned(),
            Some(other) => {
                return Err(exception::invalid_type(
                    "\"bucketName\" option",
                    other,
                    &["string"],
                ));
            }
        };
        let chunk_size_bytes = options
            .get(&Key::from("chunkSizeBytes"))
            .map_or(Ok(DEFAULT_CHUNK_SIZE_BYTES), chunk_size_option)?;
        let concerns = ["readConcern", "readPreference", "typeMap", "writeConcern"];
        let [read_concern, read_preference, type_map, write_concern] = concerns;
        let settings = Settings::from_options(
            &manager,
            &only(
                options,
                &[
                    "codec",
                    read_concern,
                    read_preference,
                    type_map,
                    write_concern,
                ],
            ),
            true,
        )?;
        if option(options, "codec").is_some() && option(options, "typeMap").is_some() {
            return Err(exception::cannot_combine_codec_and_type_map());
        }
        // Without the codec, which would change what GridFS itself reads.
        let collection_wrapper = CollectionWrapper::new(
            &manager,
            database_name,
            &bucket_name,
            &only(options, &concerns),
        )?;
        register_stream_wrapper()?;
        Ok(Self {
            manager,
            database_name: database_name.to_owned(),
            bucket_name,
            chunk_size_bytes,
            settings,
            collection_wrapper,
        })
    }

    /// `class Child extends Bucket` whose `getFilesCollection()` and
    /// `getChunksCollection()` give these collections.
    #[must_use]
    pub fn with_collections(mut self, files: Collection, chunks: Collection) -> Self {
        self.collection_wrapper = self.collection_wrapper.with_collections(files, chunks);
        self
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let mut info = PhpArray::from_iter([
            ("bucketName", Value::from(self.bucket_name.as_str())),
            ("codec", self.settings.codec_value()),
            ("databaseName", Value::from(self.database_name.as_str())),
            ("manager", self.manager.clone().object()),
            ("chunkSizeBytes", Value::Int(self.chunk_size_bytes)),
        ]);
        for (key, value) in &self.settings.debug_info() {
            if *key != Key::from("builderEncoder") {
                info.insert(key.clone(), value.clone());
            }
        }
        info
    }

    /// `delete($id)`: also deletes chunks that have no file.
    pub fn delete(&self, id: &Value) -> Result<(), Thrown> {
        if self.collection_wrapper.delete_file_and_chunks_by_id(id)? == Some(0) {
            return Err(gridfs::not_found_by_id(id, &self.files_namespace()));
        }
        Ok(())
    }

    /// `deleteByName($filename)`: all revisions.
    pub fn delete_by_name(&self, filename: &str) -> Result<(), Thrown> {
        let name = PhpString::from(filename);
        if self
            .collection_wrapper
            .delete_file_and_chunks_by_filename(&name)?
            == 0
        {
            return Err(gridfs::not_found_by_filename(filename.as_bytes()));
        }
        Ok(())
    }

    /// `downloadToStream($id, $destination)`: `destination` is a writable
    /// stream.
    pub fn download_to_stream(&self, id: &Value, destination: &Value) -> Result<(), Thrown> {
        let destination = stream_argument("$destination", destination)?;
        let source = self.open_download_stream(id)?;
        if silence(|| stream_copy_to_stream(&source, destination, None, 0))?.is_none() {
            return Err(gridfs::download_from_id_failed(id, &source, destination));
        }
        Ok(())
    }

    /// `downloadToStreamByName($filename, $destination, $options)`: the
    /// option `revision` is as for [`Self::open_download_stream_by_name`].
    pub fn download_to_stream_by_name(
        &self,
        filename: &str,
        destination: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let destination = stream_argument("$destination", destination)?;
        let source = self.open_download_stream_by_name(filename, options)?;
        if silence(|| stream_copy_to_stream(&source, destination, None, 0))?.is_none() {
            return Err(gridfs::download_from_filename_failed(
                filename,
                &source,
                destination,
            ));
        }
        Ok(())
    }

    /// `drop()`: drops the files and chunks collections.
    pub fn drop(&self) -> Result<(), Thrown> {
        self.collection_wrapper.drop_collections()
    }

    /// `if ($this->codec && ! array_key_exists('codec', $options))`.
    fn inherit_codec(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        let codec = self.settings.codec_value();
        if !codec.is_null() && options.get(&Key::from("codec")).is_none() {
            options.insert("codec", codec);
        }
        options
    }

    /// `find($filter, $options)`: documents of the files collection.
    pub fn find(&self, filter: &Value, options: &PhpArray) -> Result<ResultCursor, Thrown> {
        self.collection_wrapper
            .find_files(filter, &self.inherit_codec(options))
    }

    /// `findOne($filter, $options)`: null when there is none.
    pub fn find_one(&self, filter: &Value, options: &PhpArray) -> Result<Value, Thrown> {
        self.collection_wrapper
            .find_one_file(filter, &self.inherit_codec(options))
    }

    /// `getBucketName()`.
    pub fn bucket_name(&self) -> &str {
        &self.bucket_name
    }

    /// `getChunksCollection()`.
    pub const fn chunks_collection(&self) -> &Collection {
        self.collection_wrapper.chunks_collection()
    }

    /// `getChunkSizeBytes()`.
    pub const fn chunk_size_bytes(&self) -> i64 {
        self.chunk_size_bytes
    }

    /// `getDatabaseName()`.
    pub fn database_name(&self) -> &str {
        &self.database_name
    }

    /// `getFileDocumentForStream($stream)`: decoded by the codec, or with
    /// the type map.
    pub fn file_document_for_stream(&self, stream: &Value) -> Result<Value, Thrown> {
        let file = raw_file_document(stream)?;
        if let Some(codec) = self.settings.codec() {
            return codec.decode(&Document::from_php(&file)?.object());
        }
        apply_type_map_to_document(&file, &self.settings.type_map)
    }

    /// `getFileIdForStream($stream)`.
    pub fn file_id_for_stream(&self, stream: &Value) -> Result<Value, Thrown> {
        let file = raw_file_document(stream)?;
        // The type map with another root, to have the field `_id` always.
        let mut type_map = self.settings.type_map.clone();
        type_map.insert("root", Value::from("stdClass"));
        to_array(&apply_type_map_to_document(&file, &type_map)?)
            .get(&Key::from("_id"))
            .cloned()
            .ok_or_else(|| gridfs::corrupt_file("file._id does not exist"))
    }

    /// `getFilesCollection()`.
    pub const fn files_collection(&self) -> &Collection {
        self.collection_wrapper.files_collection()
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

    /// `openDownloadStream($id)`: a readable stream.
    pub fn open_download_stream(&self, id: &Value) -> Result<Resource, Thrown> {
        let file = self.collection_wrapper.find_file_by_id(id)?;
        if file.is_null() {
            return Err(gridfs::not_found_by_id(id, &self.files_namespace()));
        }
        self.open_download_stream_by_file(file)
    }

    /// `openDownloadStreamByName($filename, $options)`: the option
    /// `revision` is 0 for the first file with the name, 1 for the next one
    /// and so on, or -1 (the default) for the last one, -2 for the one
    /// before it and so on.
    pub fn open_download_stream_by_name(
        &self,
        filename: &str,
        options: &PhpArray,
    ) -> Result<Resource, Thrown> {
        let revision = revision(options);
        let file = self
            .collection_wrapper
            .find_file_by_filename_and_revision(&PhpString::from(filename), revision)?;
        if file.is_null() {
            return Err(gridfs::not_found_by_filename_and_revision(
                filename.as_bytes(),
                revision,
                self.files_namespace().as_bytes(),
            ));
        }
        self.open_download_stream_by_file(file)
    }

    /// `openUploadStream($filename, $options)`: a writable stream. The
    /// file is complete when the stream is closed. Options `_id`,
    /// `chunkSizeBytes` and `metadata`.
    pub fn open_upload_stream(
        &self,
        filename: &str,
        options: &PhpArray,
    ) -> Result<Resource, Thrown> {
        let path = format!(
            "{STREAM_WRAPPER_PROTOCOL}://{}/{}.files",
            encoded(self.database_name.as_bytes()),
            encoded(self.bucket_name.as_bytes())
        );
        open(
            &path,
            "w",
            self.upload_context(&PhpString::from(filename), options),
        )
    }

    /// The stream context of an upload.
    fn upload_context(&self, filename: &PhpString, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if options.get(&Key::from("chunkSizeBytes")).is_none() {
            options.insert("chunkSizeBytes", Value::Int(self.chunk_size_bytes));
        }
        PhpArray::from_iter([
            (
                "collectionWrapper",
                self.collection_wrapper.clone().object(),
            ),
            ("filename", Value::String(filename.clone())),
            ("options", Value::Array(options)),
        ])
    }

    /// The stream context of a download.
    fn download_context(&self, file: Value) -> PhpArray {
        PhpArray::from_iter([
            (
                "collectionWrapper",
                self.collection_wrapper.clone().object(),
            ),
            ("file", file),
        ])
    }

    /// `registerGlobalStreamWrapperAlias($alias)`: the names
    /// `gridfs://<alias>/<filename>` are files of this bucket, on this
    /// thread.
    pub fn register_global_stream_wrapper_alias(&self, alias: &str) -> Result<(), Thrown> {
        if alias.is_empty() || alias.contains('/') {
            return Err(exception::invalid_argument(format!(
                "The bucket alias must be a non-empty string without any slash, \"{alias}\" given"
            )));
        }
        register_stream_wrapper()?;
        let bucket = self.clone();
        StreamWrapper::set_context_resolver(
            alias.as_bytes(),
            Some(Box::new(move |path, mode, context| {
                bucket.resolve_stream_context(path, mode, context)
            })),
        );
        Ok(())
    }

    /// `rename($id, $newFilename)`.
    pub fn rename(&self, id: &Value, new_filename: &str) -> Result<(), Thrown> {
        let result = self
            .collection_wrapper
            .update_filename_for_id(id, &PhpString::from(new_filename))?;
        // Without a change, the file has the name already or is not there.
        if result.modified_count()? == 1 || result.matched_count()? == 1 {
            return Ok(());
        }
        Err(gridfs::not_found_by_id(id, &self.files_namespace()))
    }

    /// `renameByName($filename, $newFilename)`: all revisions.
    pub fn rename_by_name(&self, filename: &str, new_filename: &str) -> Result<(), Thrown> {
        let count = self.collection_wrapper.update_filename_for_filename(
            &PhpString::from(filename),
            &PhpString::from(new_filename),
        )?;
        if count == 0 {
            return Err(gridfs::not_found_by_filename(filename.as_bytes()));
        }
        Ok(())
    }

    /// `uploadFromStream($filename, $source, $options)`: `source` is a
    /// readable stream, the options are as for
    /// [`Self::open_upload_stream`]. Returns the file's ID.
    pub fn upload_from_stream(
        &self,
        filename: &str,
        source: &Value,
        options: &PhpArray,
    ) -> Result<Value, Thrown> {
        let source = stream_argument("$source", source)?;
        let destination = self.open_upload_stream(filename, options)?;
        let uploaded = self.upload(filename, source, &destination);
        // The close writes the last chunk and the file's document.
        match (fclose(&destination), uploaded) {
            (Ok(_), uploaded) => uploaded,
            (Err(thrown), Ok(_)) => Err(thrown),
            (Err(thrown), Err(previous)) => Err(thrown.append_previous(previous)),
        }
    }

    fn upload(
        &self,
        filename: &str,
        source: &Resource,
        destination: &Resource,
    ) -> Result<Value, Thrown> {
        let stream = Value::Resource(destination.clone());
        if silence(|| stream_copy_to_stream(source, destination, None, 0))?.is_none() {
            let uri = self.path_for_file(&raw_file_document(&stream)?)?;
            return Err(gridfs::upload_failed(filename, source, &uri));
        }
        self.file_id_for_stream(&stream)
    }

    /// `createPathForFile($file)`.
    fn path_for_file(&self, file: &Value) -> Result<String, Thrown> {
        let id = to_array(file)
            .get(&Key::from("_id"))
            .cloned()
            .unwrap_or_default();
        let id = match &id {
            Value::Array(_) => gridfs::id_json(&id)?,
            Value::Object(object) if !object.is_stringable() => gridfs::id_json(&id)?,
            _ => ops::to_string(&id)?.to_string_lossy().into_owned(),
        };
        Ok(format!(
            "{STREAM_WRAPPER_PROTOCOL}://{}/{}.files/{}",
            encoded(self.database_name.as_bytes()),
            encoded(self.bucket_name.as_bytes()),
            encoded(id.as_bytes())
        ))
    }

    /// `getFilesNamespace()`.
    fn files_namespace(&self) -> String {
        format!("{}.{}.files", self.database_name, self.bucket_name)
    }

    /// `openDownloadStreamByFile($file)`.
    fn open_download_stream_by_file(&self, file: Value) -> Result<Resource, Thrown> {
        let path = self.path_for_file(&file)?;
        open(&path, "r", self.download_context(file))
    }

    /// `resolveStreamContext($path, $mode, $context)`: the context of
    /// `gridfs://<alias>/<filename>`. `context` has the options that the
    /// caller gave: `revision` to read, those of an upload to write.
    pub fn resolve_stream_context(
        &self,
        path: &[u8],
        mode: &[u8],
        context: &PhpArray,
    ) -> Result<PhpArray, Thrown> {
        let filename = PhpString::from(path_part(path, 3));
        if is_read_mode(mode) {
            let revision = option(context, "revision").map_or(-1, ops::to_int);
            let file = self
                .collection_wrapper
                .find_file_by_filename_and_revision(&filename, revision)?;
            if file.is_null() {
                return Err(gridfs::not_found_by_filename_and_revision(
                    &filename, revision, path,
                ));
            }
            return Ok(self.download_context(file));
        }
        if is_write_mode(mode) {
            return Ok(self.upload_context(&filename, context));
        }
        Err(gridfs::open_mode_not_supported(mode))
    }
}

/// `getRawFileDocumentForStream($stream)`: the document of a `GridFS`
/// stream, without a type map.
fn raw_file_document(stream: &Value) -> Result<Value, Thrown> {
    let stream = stream_argument("$stream", stream)?;
    let metadata = stream_get_meta_data(stream)?;
    let data = metadata
        .get(&Key::from("wrapper_data"))
        .unwrap_or(&Value::Null);
    data.as_object()
        .and_then(|data| data.downcast_ref::<StreamWrapper>())
        .ok_or_else(|| {
            exception::invalid_type("$stream wrapper data", data, &[StreamWrapper::CLASS])
        })?
        .file()
}
