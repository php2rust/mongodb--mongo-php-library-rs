//! Upstream: mongodb/mongodb tests/GridFS/WritableStreamFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::MinKey;
use php2rs_mongodb_mongodb::exception::INVALID_ARGUMENT_EXCEPTION;
use php2rs_mongodb_mongodb::gridfs::WritableStream;

use super::fixture::*;
use crate::support::*;

fn stream(bucket: &GridFs, filename: &str, options: &PhpArray) -> Result<WritableStream, Thrown> {
    WritableStream::new(
        bucket.collection_wrapper(),
        &PhpString::from(filename),
        options,
    )
}

#[test]
fn testValidConstructorOptions() {
    let Some(bucket) = grid_fs("WritableStreamFunctionalTest::testValidConstructorOptions") else {
        return;
    };
    let options = "{'_id': 'custom-id', 'chunkSizeBytes': 2, 'metadata': {'foo': 'bar'}}";
    stream(&bucket, "filename", &ja(options)).unwrap();
}

#[test]
fn testConstructorOptionTypeChecks() {
    let Some(bucket) = grid_fs("WritableStreamFunctionalTest::testConstructorOptionTypeChecks")
    else {
        return;
    };
    for options in option_data_provider(vec![
        ("chunkSizeBytes", invalid_integer_values(true)),
        ("metadata", invalid_document_values(false)),
    ]) {
        expect_exception(
            stream(&bucket, "filename", &options),
            INVALID_ARGUMENT_EXCEPTION,
        );
    }
}

#[test]
fn testConstructorShouldRequireChunkSizeBytesOptionToBePositive() {
    let Some(bucket) =
        grid_fs("WritableStreamFunctionalTest::testConstructorShouldRequireChunkSizeBytes")
    else {
        return;
    };
    expect_exception_message(
        stream(&bucket, "filename", &ja("{'chunkSizeBytes': 0}")),
        INVALID_ARGUMENT_EXCEPTION,
        "Expected \"chunkSizeBytes\" option to be >= 1, 0 given",
    );
}

#[test]
fn testWriteBytesAlwaysUpdatesFileSize() {
    let Some(bucket) = grid_fs("WritableStreamFunctionalTest::testWriteBytes") else {
        return;
    };
    let mut stream = stream(&bucket, "filename", &ja("{'chunkSizeBytes': 1024}")).unwrap();
    assert_eq!(0, stream.size());
    for size in [512, 1024, 1536] {
        assert_eq!(512, stream.write_bytes(&[b'a'; 512]).unwrap());
        assert_eq!(size, stream.size());
    }
    stream.close().unwrap();
    assert_eq!(1536, stream.size());
}

#[test]
fn testAbortWithQueryOperatorIdDoesNotDeleteOtherFilesChunks() {
    let Some(bucket) = grid_fs("WritableStreamFunctionalTest::testAbort") else {
        return;
    };
    let other_id = bucket.upload("file1", "foobar");
    let options = php_array![
        "_id" => php_array!["$gt" => MinKey.object()],
        "chunkSizeBytes" => 2_i64,
    ];
    let mut stream = stream(&bucket, "file2", &options).unwrap();
    stream.write_bytes(b"abcd").unwrap();
    stream.abort().unwrap();

    assert_eq!(1, count(&bucket.chunks));
    let options = ja("{'typeMap': {'root': 'array'}}");
    let chunk = bucket.chunks.find_one(&j("[]"), &options).unwrap();
    assert_equals(&other_id, &at(&chunk, Value::from("files_id")));
}
