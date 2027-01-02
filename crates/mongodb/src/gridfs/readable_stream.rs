//! `MongoDB\GridFS\ReadableStream`: reads a file's chunks.
//!
//! Upstream: mongodb/mongodb src/GridFS/ReadableStream.php

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::Binary;

use super::{CollectionWrapper, exception as gridfs};
use crate::exception;
use crate::model::ResultCursor;

/// `MongoDB\GridFS\ReadableStream`: reads a file's chunks.
#[derive(Debug)]
pub struct ReadableStream {
    collection_wrapper: CollectionWrapper,
    file: Value,
    id: Value,
    buffer: Option<Vec<u8>>,
    buffer_offset: i64,
    chunk_size: i64,
    chunk_offset: i64,
    chunks: Option<ResultCursor>,
    expected_last_chunk_size: i64,
    length: i64,
    num_chunks: i64,
}

fn count(bytes: &[u8]) -> i64 {
    i64::try_from(bytes.len()).unwrap_or(i64::MAX)
}

impl ReadableStream {
    /// `new ReadableStream($collectionWrapper, $file)`: `file` is the
    /// file's document, an object.
    pub fn new(collection_wrapper: CollectionWrapper, file: Value) -> Result<Self, Thrown> {
        let fields = to_array(&file);
        let integer = |name: &str, least: i64| match fields.get(&Key::from(name)) {
            Some(Value::Int(value)) if *value >= least => Some(*value),
            _ => None,
        };
        let chunk_size = integer("chunkSize", 1)
            .ok_or_else(|| gridfs::corrupt_file("file.chunkSize is not an integer >= 1"))?;
        let length = integer("length", 0)
            .ok_or_else(|| gridfs::corrupt_file("file.length is not an integer > 0"))?;
        let id = fields
            .get(&Key::from("_id"))
            .cloned()
            .ok_or_else(|| gridfs::corrupt_file("file._id does not exist"))?;
        let (num_chunks, expected_last_chunk_size) = if length > 0 {
            let before_last = (length - 1) / chunk_size;
            (before_last + 1, length - before_last * chunk_size)
        } else {
            (0, 0)
        };
        Ok(Self {
            collection_wrapper,
            file,
            id,
            buffer: None,
            buffer_offset: 0,
            chunk_size,
            chunk_offset: 0,
            chunks: None,
            expected_last_chunk_size,
            length,
            num_chunks,
        })
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        let wrapper = &self.collection_wrapper;
        PhpArray::from_iter([
            ("bucketName", Value::from(wrapper.bucket_name())),
            ("databaseName", Value::from(wrapper.database_name())),
            ("file", self.file.clone()),
        ])
    }

    /// `getFile()`.
    pub const fn file(&self) -> &Value {
        &self.file
    }

    /// `getSize()`.
    pub const fn size(&self) -> i64 {
        self.length
    }

    /// `isEOF()`.
    pub const fn is_eof(&self) -> bool {
        if self.chunk_offset == self.num_chunks - 1 {
            return self.buffer_offset >= self.expected_last_chunk_size;
        }
        self.chunk_offset >= self.num_chunks
    }

    /// `readBytes($length)`.
    pub fn read_bytes(&mut self, length: i64) -> Result<Vec<u8>, Thrown> {
        let length = usize::try_from(length).map_err(|_| {
            exception::invalid_argument(format!("$length must be >= 0; given: {length}"))
        })?;
        if self.chunks.is_none() {
            let chunks = self
                .collection_wrapper
                .find_chunks_by_file_id(&self.id, self.chunk_offset)?;
            chunks.rewind()?;
            self.chunks = Some(chunks);
        }
        let mut data = Vec::new();
        if self.buffer.is_none() && !self.init_buffer_from_current_chunk()? {
            return Ok(data);
        }
        while data.len() < length {
            let rest = self.rest();
            if rest.is_empty() {
                if !self.init_buffer_from_next_chunk()? {
                    break;
                }
                continue;
            }
            let rest = &rest[..rest.len().min(length - data.len())];
            data.extend_from_slice(rest);
            self.buffer_offset += count(rest);
        }
        Ok(data)
    }

    /// The bytes of the buffer from the offset on.
    fn rest(&self) -> &[u8] {
        let offset = usize::try_from(self.buffer_offset).unwrap_or(usize::MAX);
        self.buffer
            .as_deref()
            .and_then(|buffer| buffer.get(offset..))
            .unwrap_or_default()
    }

    /// `seek($offset)`.
    pub fn seek(&mut self, offset: i64) -> Result<(), Thrown> {
        if offset < 0 || offset > self.length {
            return Err(exception::invalid_argument(format!(
                "$offset must be >= 0 and <= {}; given: {offset}",
                self.length
            )));
        }
        let last_chunk_offset = self.chunk_offset;
        self.chunk_offset = offset / self.chunk_size;
        self.buffer_offset = offset % self.chunk_size;
        if last_chunk_offset == self.chunk_offset {
            return Ok(());
        }
        let Some(chunks) = &self.chunks else {
            return Ok(());
        };
        // The current chunk changes.
        self.buffer = None;
        if last_chunk_offset > self.chunk_offset {
            // A cursor does not go back.
            self.chunks = None;
            return Ok(());
        }
        for _ in last_chunk_offset..self.chunk_offset {
            chunks.next()?;
        }
        Ok(())
    }

    /// `tell()`.
    pub const fn tell(&self) -> i64 {
        self.chunk_offset * self.chunk_size + self.buffer_offset
    }

    /// `initBufferFromCurrentChunk()`: whether there is a chunk.
    fn init_buffer_from_current_chunk(&mut self) -> Result<bool, Thrown> {
        if self.chunk_offset == 0 && self.num_chunks == 0 {
            return Ok(false);
        }
        let Some(chunks) = &self.chunks else {
            return Ok(false);
        };
        let Some(chunk) = chunks.current()? else {
            return Err(gridfs::missing_chunk(self.chunk_offset));
        };
        let chunk = to_array(&chunk);
        let field = |name: &str| chunk.get(&Key::from(name)).unwrap_or(&Value::Null);
        let index = field("n");
        if !index.identical(&Value::Int(self.chunk_offset)) {
            return Err(gridfs::unexpected_index(
                ops::to_int(index),
                self.chunk_offset,
            ));
        }
        let data = field("data")
            .as_object()
            .and_then(|data| data.downcast_ref::<Binary>())
            .ok_or_else(|| gridfs::invalid_chunk_data(self.chunk_offset))?
            .data()
            .to_vec();
        let actual = count(&data);
        // PHP keeps the chunk also when its size is wrong.
        self.buffer = Some(data);
        let expected = if self.chunk_offset == self.num_chunks - 1 {
            self.expected_last_chunk_size
        } else {
            self.chunk_size
        };
        if actual != expected {
            return Err(gridfs::unexpected_size(actual, expected));
        }
        Ok(true)
    }

    /// `initBufferFromNextChunk()`: whether there is one.
    fn init_buffer_from_next_chunk(&mut self) -> Result<bool, Thrown> {
        if self.chunk_offset == self.num_chunks - 1 {
            return Ok(false);
        }
        let Some(chunks) = &self.chunks else {
            return Ok(false);
        };
        self.buffer_offset = 0;
        self.chunk_offset += 1;
        chunks.next()?;
        self.init_buffer_from_current_chunk()
    }
}
