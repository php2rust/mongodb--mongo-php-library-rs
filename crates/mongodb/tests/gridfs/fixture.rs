//! `FunctionalTestCase` of the `GridFS` tests, `TestFile` and its codec, and
//! `UnusableStream`.
//!
//! Upstream: mongodb/mongodb tests/GridFS/FunctionalTestCase.php tests/GridFS/UnusableStream.php tests/Fixtures/Codec/TestFileCodec.php tests/Fixtures/Document/TestFile.php

use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::hash_context::HashContext;
use php2rs_compatibility_tools::value::stream::{
    Resource, StreamError, fopen, fwrite, get_resource_type, rewind, stream_get_contents,
};
use php2rs_compatibility_tools::value::stream_wrapper::{
    Answer, StreamWrapper, stream_wrapper_register,
};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::{Binary, Document, TypeMap};
use php2rs_mongodb_mongodb::codec::{Decoder, DocumentCodec, DocumentCodecObject, Encoder};
use php2rs_mongodb_mongodb::gridfs::{Bucket, CollectionWrapper};
use php2rs_mongodb_mongodb::{Collection, exception};

use crate::support::*;

pub const CORRUPT_FILE: &str = "MongoDB\\GridFS\\Exception\\CorruptFileException";
pub const FILE_NOT_FOUND: &str = "MongoDB\\GridFS\\Exception\\FileNotFoundException";
pub const LOGIC: &str = "MongoDB\\GridFS\\Exception\\LogicException";
pub const STREAM: &str = "MongoDB\\GridFS\\Exception\\StreamException";
pub const BSON_DOCUMENT: &str = "MongoDB\\Model\\BSONDocument";

/// `setUp()`: a bucket in a database that no other test uses, as the tests
/// run in parallel. It is dropped at the end.
pub struct GridFs {
    pub fixture: Functional,
    pub bucket: Bucket,
    pub files: Collection,
    pub chunks: Collection,
}

pub fn grid_fs(test: &str) -> Option<GridFs> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let database = own_database(&format!("gridfs_{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let fixture = functional_in(&database, test)?;
    fixture.drop_database();
    let collection = |name: &str| {
        Collection::new(fixture.manager.clone(), &database, name, &PhpArray::new()).unwrap()
    };
    Some(GridFs {
        bucket: Bucket::new(fixture.manager.clone(), &database, &PhpArray::new()).unwrap(),
        files: collection("fs.files"),
        chunks: collection("fs.chunks"),
        fixture,
    })
}

impl Drop for GridFs {
    fn drop(&mut self) {
        self.fixture.drop_database();
    }
}

impl Deref for GridFs {
    type Target = Bucket;

    fn deref(&self) -> &Bucket {
        &self.bucket
    }
}

impl GridFs {
    /// `new Bucket($this->manager, $this->getDatabaseName(), $options)`.
    pub fn bucket(&self, options: &PhpArray) -> Result<Bucket, Thrown> {
        Bucket::new(
            self.fixture.manager.clone(),
            &self.fixture.database,
            options,
        )
    }

    /// `new CollectionWrapper($this->manager, $this->getDatabaseName(), 'fs')`.
    pub fn collection_wrapper(&self) -> CollectionWrapper {
        CollectionWrapper::new(
            &self.fixture.manager,
            &self.fixture.database,
            "fs",
            &PhpArray::new(),
        )
        .unwrap()
    }

    /// `$this->bucket->uploadFromStream($filename, self::createStream($data))`.
    #[track_caller]
    pub fn upload(&self, filename: &str, data: &str) -> Value {
        upload(&self.bucket, filename, data)
    }

    /// `assertCollectionCount()` of both collections.
    #[track_caller]
    pub fn assert_counts(&self, files: i64, chunks: i64) {
        assert_eq!(files, count(&self.files), "files");
        assert_eq!(chunks, count(&self.chunks), "chunks");
    }

    /// `$this->filesCollection->findOne($filter, $options)`.
    #[track_caller]
    pub fn file(&self, filter: &Value, options: &str) -> Value {
        self.files.find_one(filter, &ja(options)).unwrap()
    }
}

/// `$bucket->uploadFromStream($filename, self::createStream($data))`.
#[track_caller]
pub fn upload(bucket: &Bucket, filename: &str, data: &str) -> Value {
    bucket
        .upload_from_stream(filename, &create_stream(data), &PhpArray::new())
        .unwrap()
}

#[track_caller]
pub fn count(collection: &Collection) -> i64 {
    collection
        .count_documents(&j("[]"), &PhpArray::new())
        .unwrap()
}

/// `new Binary($data)`.
pub fn binary(data: &str) -> Value {
    Binary::new(data, 0).unwrap().object()
}

/// `createStream($data)`.
pub fn create_stream(data: &str) -> Value {
    let stream = open("php://temp", "w+b");
    assert_eq!(
        Some(i64::try_from(data.len()).unwrap()),
        fwrite(&stream, data.as_bytes()).unwrap()
    );
    assert!(rewind(&stream).unwrap());
    Value::Resource(stream)
}

/// `fopen($filename, $mode)`.
#[track_caller]
pub fn open(filename: &str, mode: &str) -> Resource {
    fopen(filename.as_bytes(), mode.as_bytes())
        .unwrap()
        .expect("the stream opens")
}

/// The stream in `value`.
#[track_caller]
pub fn resource(value: &Value) -> &Resource {
    match value {
        Value::Resource(stream) => stream,
        other => panic!("{other:?} is not a stream"),
    }
}

/// `assertStreamContents($expected, $stream)`: from the start of the
/// stream.
#[track_caller]
pub fn assert_stream_contents(expected: &str, stream: &Resource) {
    assert_eq!("stream", get_resource_type(stream));
    let contents = stream_get_contents(stream, None, 0).unwrap().unwrap();
    // Without the contents in the message, which can be long.
    assert_eq!(expected.len(), contents.len());
    assert!(expected.as_bytes() == &*contents, "other contents");
}

/// What the stream functions of a user stream wrapper throw.
#[track_caller]
pub fn thrown<T>(result: Result<T, StreamError>) -> Result<T, Thrown> {
    result.map_err(|error| match error {
        StreamError::Thrown(thrown) => thrown,
        other @ StreamError::Unsupported(_) => panic!("{other:?}"),
    })
}

/// `getInvalidStreamValues()`.
pub fn invalid_stream_values() -> Vec<Value> {
    vec![
        Value::Null,
        Value::Int(123),
        Value::from("foo"),
        j("[]"),
        Value::new_object(HashContext::init("md5").unwrap()),
    ]
}

/// `UnusableStream`: it opens, and then nothing works.
#[derive(Debug)]
pub struct UnusableStream;

impl UnusableStream {
    /// `UnusableStream::register()`.
    pub fn register() {
        let class = "MongoDB\\Tests\\GridFS\\UnusableStream";
        assert!(stream_wrapper_register("unusable", class, |_| Box::new(Self)).unwrap());
    }
}

impl StreamWrapper for UnusableStream {
    fn stream_close(&self) -> Answer<()> {
        Ok(())
    }

    fn stream_eof(&self) -> Answer<bool> {
        Ok(true)
    }

    fn stream_open(&self, _: &[u8], _: &[u8]) -> Answer<bool> {
        Ok(true)
    }

    fn stream_read(&self, _: usize) -> Answer<Option<Vec<u8>>> {
        Ok(None)
    }

    fn stream_seek(&self, _: i64, _: i64) -> Answer<bool> {
        Ok(true)
    }

    fn stream_stat(&self) -> Answer<Option<PhpArray>> {
        Ok(Some(PhpArray::new()))
    }

    fn stream_tell(&self) -> Answer<Option<i64>> {
        Ok(Some(0))
    }

    fn stream_write(&self, _: &[u8]) -> Answer<Option<usize>> {
        Ok(Some(0))
    }
}

/// `TestFile`.
#[derive(Debug, Clone)]
pub struct TestFile {
    pub id: Value,
    pub length: i64,
    pub chunk_size: i64,
    pub upload_date: Value,
    pub filename: String,
    pub metadata: Value,
}

impl PhpObject for TestFile {
    fn class(&self) -> &'static str {
        "MongoDB\\Tests\\Fixtures\\Document\\TestFile"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("id", self.id.clone()),
            ("length", Value::Int(self.length)),
            ("chunkSize", Value::Int(self.chunk_size)),
            ("uploadDate", self.upload_date.clone()),
            ("filename", Value::from(self.filename.as_str())),
            ("metadata", self.metadata.clone()),
        ])
    }
}

/// `$this->assertInstanceOf(TestFile::class, $value)`.
#[track_caller]
pub fn test_file(value: &Value) -> &TestFile {
    value
        .as_object()
        .and_then(|object| object.downcast_ref())
        .unwrap_or_else(|| panic!("{value:?} is not a TestFile"))
}

struct TestFileCodec;

/// `new TestFileCodec()`.
pub fn test_file_codec() -> Value {
    DocumentCodecObject::new(
        "MongoDB\\Tests\\Fixtures\\Codec\\TestFileCodec",
        TestFileCodec,
    )
    .object()
}

fn as_document(value: &Value) -> Option<&Document> {
    value.as_object()?.downcast_ref()
}

impl Decoder for TestFileCodec {
    fn can_decode(&self, value: &Value) -> bool {
        as_document(value).is_some()
    }

    fn decode(&self, value: &Value) -> Result<Value, Thrown> {
        let document =
            as_document(value).ok_or_else(|| exception::invalid_decodable_value(value))?;
        let metadata = if document.has("metadata") {
            let metadata = document.get("metadata")?;
            as_document(&metadata)
                .expect("a document")
                .to_php(&TypeMap::default())?
        } else {
            Value::Null
        };
        Ok(Value::new_object(TestFile {
            id: document.get("_id")?,
            length: ops::to_int(&document.get("length")?),
            chunk_size: ops::to_int(&document.get("chunkSize")?),
            upload_date: document.get("uploadDate")?,
            filename: ops::to_string(&document.get("filename")?)?
                .to_string_lossy()
                .into_owned(),
            metadata,
        }))
    }
}

impl Encoder for TestFileCodec {
    fn can_encode(&self, value: &Value) -> bool {
        value
            .as_object()
            .is_some_and(|object| object.downcast_ref::<TestFile>().is_some())
    }

    fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        let file = value
            .as_object()
            .and_then(|object| object.downcast_ref::<TestFile>())
            .ok_or_else(|| exception::invalid_encodable_value(value))?;
        Ok(document(PhpArray::from_iter([
            ("_id", file.id.clone()),
            ("length", Value::Int(file.length)),
            ("chunkSize", Value::Int(file.chunk_size)),
            ("uploadDate", file.upload_date.clone()),
            ("filename", Value::from(file.filename.as_str())),
        ])))
    }
}

impl DocumentCodec for TestFileCodec {}
