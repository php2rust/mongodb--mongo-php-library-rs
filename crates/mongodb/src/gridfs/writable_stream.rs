//! `MongoDB\GridFS\WritableStream`: writes a file's chunks, and its
//! document at the end.
//!
//! Upstream: mongodb/mongodb src/GridFS/WritableStream.php

use std::mem;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use php2rs_ext_mongodb::bson::{Binary, ObjectId, UtcDateTime};
use php2rs_ext_mongodb::exception::RUNTIME_EXCEPTION;

use super::{CollectionWrapper, DEFAULT_CHUNK_SIZE_BYTES};
use crate::exception;
use crate::functions::{is_document, option};

/// `MongoDB\GridFS\WritableStream`: writes a file's chunks, and its document at
/// the end.
#[derive(Debug)]
pub struct WritableStream {
    collection_wrapper: CollectionWrapper,
    buffer: Vec<u8>,
    chunk_offset: i64,
    chunk_size: usize,
    file: PhpArray,
    is_closed: bool,
    length: i64,
}

/// The option `chunkSizeBytes`, checked.
pub(super) fn chunk_size_option(value: &Value) -> Result<i64, Thrown> {
    let Value::Int(size) = value else {
        return Err(exception::invalid_type(
            "\"chunkSizeBytes\" option",
            value,
            &["integer"],
        ));
    };
    if *size < 1 {
        return Err(exception::invalid_argument(format!(
            "Expected \"chunkSizeBytes\" option to be >= 1, {size} given"
        )));
    }
    Ok(*size)
}

impl WritableStream {
    /// `new WritableStream($collectionWrapper, $filename, $options)`:
    /// options `_id`, `chunkSizeBytes` and `metadata`.
    pub fn new(
        collection_wrapper: CollectionWrapper,
        filename: &PhpString,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let chunk_size = options
            .get(&Key::from("chunkSizeBytes"))
            .map_or(Ok(DEFAULT_CHUNK_SIZE_BYTES), chunk_size_option)?;
        if let Some(metadata) = option(options, "metadata").filter(|value| !is_document(value)) {
            return Err(exception::expected_document_type(
                "\"metadata\" option",
                metadata,
            ));
        }
        let id = options
            .get(&Key::from("_id"))
            .cloned()
            .unwrap_or_else(|| ObjectId::generate().object());
        let mut file = PhpArray::from_iter([
            ("_id", id),
            ("chunkSize", Value::Int(chunk_size)),
            ("filename", Value::String(filename.clone())),
            ("length", Value::Null),
            ("uploadDate", Value::Null),
        ]);
        if let Some(metadata) = options.get(&Key::from("metadata")) {
            file.insert("metadata", metadata.clone());
        }
        Ok(Self {
            collection_wrapper,
            buffer: Vec::new(),
            chunk_offset: 0,
            chunk_size: usize::try_from(chunk_size).unwrap_or(usize::MAX),
            file,
            is_closed: false,
            length: 0,
        })
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let wrapper = &self.collection_wrapper;
        PhpArray::from_iter([
            ("bucketName", Value::from(wrapper.bucket_name())),
            ("databaseName", Value::from(wrapper.database_name())),
            ("file", Value::Array(self.file.clone())),
        ])
    }

    /// `close()`: writes the last chunk and the file's document, the first
    /// time.
    pub fn close(&mut self) -> Result<(), Thrown> {
        if self.is_closed {
            return Ok(());
        }
        self.insert_chunk_from_buffer()?;
        self.file.insert("length", Value::Int(self.length));
        self.file.insert("uploadDate", UtcDateTime::now().object());
        let inserted = self
            .collection_wrapper
            .insert_file(&Value::Array(self.file.clone()));
        self.abort_on_error(inserted)?;
        self.is_closed = true;
        Ok(())
    }

    /// `getFile()`.
    pub fn file(&self) -> Value {
        StdClass::object(self.file.clone())
    }

    /// `getSize()`, also `tell()`.
    pub fn size(&self) -> i64 {
        self.length
            .saturating_add(i64::try_from(self.buffer.len()).unwrap_or(i64::MAX))
    }

    /// `writeBytes($data)`: how many bytes were taken, 0 once closed.
    pub fn write_bytes(&mut self, data: &[u8]) -> Result<usize, Thrown> {
        if self.is_closed {
            return Ok(0);
        }
        let mut rest = data;
        while !rest.is_empty() {
            let (taken, after) = rest.split_at(rest.len().min(self.chunk_size - self.buffer.len()));
            self.buffer.extend_from_slice(taken);
            rest = after;
            if self.buffer.len() == self.chunk_size {
                self.insert_chunk_from_buffer()?;
            }
        }
        Ok(data.len())
    }

    /// `abort()`: deletes the chunks written so far.
    pub fn abort(&mut self) -> Result<(), Thrown> {
        let id = self
            .file
            .get(&Key::from("_id"))
            .cloned()
            .unwrap_or_default();
        match self.collection_wrapper.delete_chunks_by_files_id(&id) {
            // An error is being handled already.
            Err(thrown) if !exception::is_a(&thrown.class, RUNTIME_EXCEPTION) => Err(thrown),
            _ => {
                self.is_closed = true;
                Ok(())
            }
        }
    }

    /// `catch (DriverRuntimeException $e) { $this->abort(); throw $e; }`.
    fn abort_on_error(&mut self, inserted: Result<(), Thrown>) -> Result<(), Thrown> {
        if let Err(thrown) = &inserted
            && exception::is_a(&thrown.class, RUNTIME_EXCEPTION)
        {
            self.abort()?;
        }
        inserted
    }

    /// `insertChunkFromBuffer()`.
    fn insert_chunk_from_buffer(&mut self) -> Result<(), Thrown> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        let data = mem::take(&mut self.buffer);
        let length = i64::try_from(data.len()).unwrap_or(i64::MAX);
        let chunk = PhpArray::from_iter([
            (
                "files_id",
                self.file
                    .get(&Key::from("_id"))
                    .cloned()
                    .unwrap_or_default(),
            ),
            ("n", Value::Int(self.chunk_offset)),
            (
                "data",
                Binary::new(data, i64::from(Binary::TYPE_GENERIC))?.object(),
            ),
        ]);
        let inserted = self.collection_wrapper.insert_chunk(&Value::Array(chunk));
        self.abort_on_error(inserted)?;
        self.length = self.length.saturating_add(length);
        self.chunk_offset += 1;
        Ok(())
    }
}
