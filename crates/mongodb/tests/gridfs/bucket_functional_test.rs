//! Upstream: mongodb/mongodb tests/GridFS/BucketFunctionalTest.php

use php2rs_compatibility_tools::value::stream::{fclose, fread, fwrite, stream_get_contents};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::MinKey;
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference, WriteConcern};
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::exception::INVALID_ARGUMENT_EXCEPTION;
use php2rs_mongodb_mongodb::gridfs::{Bucket, CollectionWrapper};
use php2rs_mongodb_mongodb::operation::ListIndexes;

use super::fixture::*;
use crate::fixtures::test_document_codec;
use crate::support::*;

fn set_up(test: &str) -> Option<GridFs> {
    grid_fs(&format!("BucketFunctionalTest::{test}"))
}

fn none() -> PhpArray {
    PhpArray::new()
}

/// `['$gt' => new MinKey()]`.
fn query_operator_id() -> Value {
    Value::Array(php_array!["$gt" => MinKey.object()])
}

/// `provideInputDataAndExpectedChunks()`.
fn input_data() -> Vec<(String, i64)> {
    [
        ("", 0, 0),
        ("foobar", 1, 1),
        ("a", 261_120, 1),
        ("a", 261_121, 2),
        ("a", 522_240, 2),
        ("a", 522_241, 3),
        ("foobar", 43_520, 1),
        ("foobar", 43_521, 2),
        ("foobar", 87_040, 2),
        ("foobar", 87_041, 3),
    ]
    .map(|(text, times, chunks)| (text.repeat(times), chunks))
    .into()
}

/// `provideInvalidGridFSStreamValues()`.
fn invalid_grid_fs_streams() -> Vec<Value> {
    let mut values = invalid_stream_values();
    values.push(create_stream(""));
    values
}

/// Uploads a file "filename" with each of `contents`.
fn upload_revisions(bucket: &GridFs, contents: &[&str]) {
    for contents in contents {
        bucket.upload("filename", contents);
        // The revisions must have different upload dates.
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// The options for a revision.
fn revision(revision: i64) -> PhpArray {
    php_array!["revision" => revision]
}

/// `assertStreamContents($expected, $bucket->openDownloadStreamByName($filename))`.
#[track_caller]
fn assert_file(expected: &str, bucket: &GridFs, filename: &str, options: &PhpArray) {
    let stream = bucket
        .open_download_stream_by_name(filename, options)
        .unwrap();
    assert_stream_contents(expected, &stream);
}

/// `self::uploadFromStream()` of the three files of the find tests.
fn upload_three(bucket: &Bucket) {
    upload(bucket, "a", "foo");
    upload(bucket, "b", "foobar");
    upload(bucket, "c", "foobarbaz");
}

fn with_file_codec(bucket: &GridFs) -> Bucket {
    bucket
        .bucket(&php_array!["codec" => test_file_codec()])
        .unwrap()
}

/// The `$eq` filters of the ID in `filter`.
#[track_caller]
fn assert_id_filter(id: &Value, filter: &Value) {
    let field = if get(filter, "_id").is_some() {
        "_id"
    } else {
        "files_id"
    };
    assert_equals(id, &get(filter, &format!("{field}.$eq")).unwrap());
}

#[test]
fn testValidConstructorOptions() {
    let Some(bucket) = set_up("testValidConstructorOptions") else {
        return;
    };
    let options = php_array![
        "bucketName" => "test",
        "chunkSizeBytes" => 8192_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "readPreference" => ReadPreference::new(ReadPreference::PRIMARY).unwrap().object(),
        "writeConcern" => WriteConcern::new(&Value::from(WriteConcern::MAJORITY), Some(1000), None)
            .unwrap()
            .object(),
    ];
    bucket.bucket(&options).unwrap();
}

#[test]
fn testConstructorOptionTypeChecks() {
    let Some(bucket) = set_up("testConstructorOptionTypeChecks") else {
        return;
    };
    for options in option_data_provider(vec![
        ("bucketName", invalid_string_values(true)),
        ("chunkSizeBytes", invalid_integer_values(true)),
        ("codec", invalid_document_codec_values()),
        ("readConcern", invalid_read_concern_values(false)),
        ("readPreference", invalid_read_preference_values(false)),
        ("typeMap", invalid_array_values(false)),
        ("writeConcern", invalid_write_concern_values(false)),
    ]) {
        expect_exception(bucket.bucket(&options), INVALID_ARGUMENT_EXCEPTION);
    }
}

#[test]
fn testConstructorShouldRequireChunkSizeBytesOptionToBePositive() {
    let Some(bucket) = set_up("testConstructorShouldRequireChunkSizeBytes") else {
        return;
    };
    expect_exception_message(
        bucket.bucket(&ja("{'chunkSizeBytes': 0}")),
        INVALID_ARGUMENT_EXCEPTION,
        "Expected \"chunkSizeBytes\" option to be >= 1, 0 given",
    );
}

#[test]
fn testConstructorWithCodecAndTypeMapOptions() {
    let Some(bucket) = set_up("testConstructorWithCodecAndTypeMapOptions") else {
        return;
    };
    let options = php_array![
        "codec" => test_document_codec(),
        "typeMap" => ja("{'root': 'array', 'document': 'array'}"),
    ];
    expect_exception_message(
        bucket.bucket(&options),
        INVALID_ARGUMENT_EXCEPTION,
        "Cannot provide both \"codec\" and \"typeMap\" options",
    );
}

#[test]
fn testDelete() {
    let Some(bucket) = set_up("testDelete") else {
        return;
    };
    for (input, chunks) in input_data() {
        let id = bucket.upload("filename", &input);
        bucket.assert_counts(1, chunks);
        bucket.delete(&id).unwrap();
        bucket.assert_counts(0, 0);
    }
}

#[test]
fn testDeleteShouldRequireFileToExist() {
    let Some(bucket) = set_up("testDeleteShouldRequireFileToExist") else {
        return;
    };
    expect_exception(
        bucket.delete(&Value::from("nonexistent-id")),
        FILE_NOT_FOUND,
    );
}

#[test]
fn testDeleteStillRemovesChunksIfFileDoesNotExist() {
    let Some(bucket) = set_up("testDeleteStillRemovesChunks") else {
        return;
    };
    for (input, chunks) in input_data() {
        let id = bucket.upload("filename", &input);
        bucket.assert_counts(1, chunks);
        let filter = Value::Array(php_array!["_id" => id.clone()]);
        bucket.files.delete_one(&filter, &none()).unwrap();
        expect_exception(bucket.delete(&id), FILE_NOT_FOUND);
        bucket.assert_counts(0, 0);
    }
}

#[test]
fn testDeleteUsesEqOperatorForId() {
    let Some(bucket) = set_up("testDeleteUsesEqOperatorForId") else {
        return;
    };
    let id = bucket.upload("filename", "foobar");
    let commands = observe(|| bucket.delete(&id).unwrap());
    let deletes: Vec<_> = commands
        .iter()
        .filter(|command| command.started.command_name() == "delete")
        .collect();
    assert_eq!(2, deletes.len());
    for delete in deletes {
        assert_id_filter(&id, &delete.at("deletes.0.q").unwrap());
    }
}

/// Servers from 8.1 refuse such filters (SERVER-92488).
fn refuses_query_operator_ids(bucket: &GridFs) -> bool {
    !bucket.fixture.is_older_than(8, 1)
}

#[test]
fn testDeleteWithQueryOperatorIdDoesNotDeleteAnyFile() {
    let Some(bucket) = set_up("testDeleteWithQueryOperatorId") else {
        return;
    };
    if refuses_query_operator_ids(&bucket) {
        return;
    }
    bucket.upload("filename", "foobar");
    bucket.assert_counts(1, 1);
    expect_exception(bucket.delete(&query_operator_id()), FILE_NOT_FOUND);
    bucket.assert_counts(1, 1);
}

#[test]
fn testDeleteByName() {
    let Some(bucket) = set_up("testDeleteByName") else {
        return;
    };
    upload_revisions(&bucket, &["foobar1", "foobar2", "foobar3"]);
    bucket.upload("other", "foobar");
    bucket.assert_counts(4, 4);
    bucket.delete_by_name("filename").unwrap();
    bucket.assert_counts(1, 1);
    bucket.delete_by_name("other").unwrap();
    bucket.assert_counts(0, 0);
}

#[test]
fn testDeleteByNameShouldRequireFileToExist() {
    let Some(bucket) = set_up("testDeleteByNameShouldRequireFileToExist") else {
        return;
    };
    expect_exception(bucket.delete_by_name("nonexistent-name"), FILE_NOT_FOUND);
}

/// Uploads a file, runs `change` with the filter of its chunk, and reads
/// the file.
#[track_caller]
fn corrupt(test: &str, change: impl FnOnce(&Collection, &Value), message: &str) {
    let Some(bucket) = set_up(test) else {
        return;
    };
    let id = bucket.upload("filename", "foobar");
    let filter = jv("{'files_id': '?0', 'n': 0}", std::slice::from_ref(&id));
    change(&bucket.chunks, &filter);
    let stream = bucket.open_download_stream(&id).unwrap();
    expect_exception_message(
        stream_get_contents(&stream, None, -1),
        CORRUPT_FILE,
        message,
    );
}

#[test]
fn testDownloadingFileWithMissingChunk() {
    corrupt(
        "testDownloadingFileWithMissingChunk",
        |chunks, filter| {
            chunks.delete_one(filter, &none()).unwrap();
        },
        "Chunk not found for index \"0\"",
    );
}

#[test]
fn testDownloadingFileWithUnexpectedChunkIndex() {
    corrupt(
        "testDownloadingFileWithUnexpectedChunkIndex",
        |chunks, filter| {
            chunks
                .update_one(filter, &j("{'$set': {'n': 1}}"), &none())
                .unwrap();
        },
        "Expected chunk to have index \"0\" but found \"1\"",
    );
}

#[test]
fn testDownloadingFileWithUnexpectedChunkSize() {
    corrupt(
        "testDownloadingFileWithUnexpectedChunkSize",
        |chunks, filter| {
            let update = jv("{'$set': {'data': '?0'}}", &[binary("fooba")]);
            chunks.update_one(filter, &update, &none()).unwrap();
        },
        "Expected chunk to have size \"6\" but found \"5\"",
    );
}

#[test]
fn testDownloadToStream() {
    let Some(bucket) = set_up("testDownloadToStream") else {
        return;
    };
    for (input, _) in input_data() {
        let id = bucket.upload("filename", &input);
        let destination = create_stream("");
        bucket.download_to_stream(&id, &destination).unwrap();
        assert_stream_contents(&input, resource(&destination));
    }
}

#[test]
fn testDownloadToStreamUsesEqOperatorForId() {
    let Some(bucket) = set_up("testDownloadToStreamUsesEqOperatorForId") else {
        return;
    };
    let id = bucket.upload("filename", "foobar");
    let destination = create_stream("");
    let commands = observe(|| bucket.download_to_stream(&id, &destination).unwrap());
    assert_eq!(2, commands.len());
    for command in &commands {
        assert_eq!("find", command.started.command_name());
        assert_id_filter(&id, &command.at("filter").unwrap());
    }
}

#[test]
fn testDownloadToStreamWithQueryOperatorIdDoesNotMatchAnyFile() {
    let Some(bucket) = set_up("testDownloadToStreamWithQueryOperatorId") else {
        return;
    };
    bucket.upload("filename", "foobar");
    expect_exception(
        bucket.download_to_stream(&query_operator_id(), &create_stream("")),
        FILE_NOT_FOUND,
    );
}

#[test]
fn testDownloadToStreamShouldRequireDestinationStream() {
    let Some(bucket) = set_up("testDownloadToStreamShouldRequireDestinationStream") else {
        return;
    };
    for destination in invalid_stream_values() {
        expect_exception(
            bucket.download_to_stream(&Value::from("id"), &destination),
            INVALID_ARGUMENT_EXCEPTION,
        );
    }
}

#[test]
fn testDownloadToStreamShouldRequireFileToExist() {
    let Some(bucket) = set_up("testDownloadToStreamShouldRequireFileToExist") else {
        return;
    };
    expect_exception(
        bucket.download_to_stream(&Value::from("nonexistent-id"), &create_stream("")),
        FILE_NOT_FOUND,
    );
}

/// The options of the revision tests, with the contents that they give.
fn revisions() -> [(PhpArray, &'static str); 7] {
    [
        (none(), "baz"),
        (revision(-3), "foo"),
        (revision(-2), "bar"),
        (revision(-1), "baz"),
        (revision(0), "foo"),
        (revision(1), "bar"),
        (revision(2), "baz"),
    ]
}

/// `provideNonexistentFilenameAndRevision()`.
const NONEXISTENT_REVISIONS: [(&str, i64); 4] = [
    ("filename", 2),
    ("filename", -3),
    ("nonexistent-filename", 0),
    ("nonexistent-filename", -1),
];

#[test]
fn testDownloadToStreamByName() {
    let Some(bucket) = set_up("testDownloadToStreamByName") else {
        return;
    };
    upload_revisions(&bucket, &["foo", "bar", "baz"]);
    for (options, expected) in revisions() {
        let destination = create_stream("");
        bucket
            .download_to_stream_by_name("filename", &destination, &options)
            .unwrap();
        assert_stream_contents(expected, resource(&destination));
    }
}

#[test]
fn testDownloadToStreamByNameShouldRequireDestinationStream() {
    let Some(bucket) = set_up("testDownloadToStreamByNameShouldRequireDestination") else {
        return;
    };
    for destination in invalid_stream_values() {
        expect_exception(
            bucket.download_to_stream_by_name("filename", &destination, &none()),
            INVALID_ARGUMENT_EXCEPTION,
        );
    }
}

#[test]
fn testDownloadToStreamByNameShouldRequireFilenameAndRevisionToExist() {
    let Some(bucket) = set_up("testDownloadToStreamByNameShouldRequireFilename") else {
        return;
    };
    upload_revisions(&bucket, &["foo", "bar"]);
    for (filename, number) in NONEXISTENT_REVISIONS {
        expect_exception(
            bucket.download_to_stream_by_name(filename, &create_stream(""), &revision(number)),
            FILE_NOT_FOUND,
        );
    }
}

#[test]
fn testDrop() {
    let Some(bucket) = set_up("testDrop") else {
        return;
    };
    bucket.upload("filename", "foobar");
    bucket.assert_counts(1, 1);
    bucket.bucket.drop().unwrap();
    bucket.fixture.assert_collection_exists("fs.files", false);
    bucket.fixture.assert_collection_exists("fs.chunks", false);
}

/// The filter and the options of the find tests: the files up to 6 bytes,
/// the longest first.
fn find_arguments() -> (Value, PhpArray) {
    (
        j("{'length': {'$lte': 6}}"),
        ja("{'projection': {'filename': 1, 'length': 1, '_id': 0}, 'sort': {'length': -1}}"),
    )
}

#[test]
fn testFind() {
    let Some(bucket) = set_up("testFind") else {
        return;
    };
    upload_three(&bucket);
    let (filter, options) = find_arguments();
    let cursor = bucket.find(&filter, &options).unwrap();
    let expected = [
        j("{'filename': 'b', 'length': 6}"),
        j("{'filename': 'a', 'length': 3}"),
    ];
    assert_same_documents(&expected, &cursor.to_array().unwrap());
}

/// `current($cursor->toArray())` of `$bucket->find([], $options)`, with one
/// file "a".
#[track_caller]
fn find_a(bucket: &Bucket, options: &PhpArray) -> Value {
    upload(bucket, "a", "foo");
    let files = bucket.find(&j("[]"), options).unwrap();
    files.to_array().unwrap().remove(0)
}

#[test]
fn testFindUsesTypeMap() {
    let Some(bucket) = set_up("testFindUsesTypeMap") else {
        return;
    };
    assert_instance_of(BSON_DOCUMENT, &find_a(&bucket, &none()));
}

#[test]
fn testFindUsesCodec() {
    let Some(bucket) = set_up("testFindUsesCodec") else {
        return;
    };
    let file = find_a(&bucket, &php_array!["codec" => test_file_codec()]);
    assert_eq!("a", test_file(&file).filename);
}

#[test]
fn testFindInheritsBucketCodec() {
    let Some(bucket) = set_up("testFindInheritsBucketCodec") else {
        return;
    };
    let file = find_a(&with_file_codec(&bucket), &none());
    assert_eq!("a", test_file(&file).filename);
}

#[test]
fn testFindResetsInheritedBucketCodec() {
    let Some(bucket) = set_up("testFindResetsInheritedBucketCodec") else {
        return;
    };
    let file = find_a(&with_file_codec(&bucket), &ja("{'codec': null}"));
    assert_instance_of(BSON_DOCUMENT, &file);
    assert_equals(&Value::from("a"), &at(&file, "filename"));
}

#[test]
fn testFindOne() {
    let Some(bucket) = set_up("testFindOne") else {
        return;
    };
    upload_three(&bucket);
    let (filter, options) = find_arguments();
    let file = bucket.find_one(&filter, &options).unwrap();
    assert_instance_of(BSON_DOCUMENT, &file);
    assert_same_document(&j("{'filename': 'b', 'length': 6}"), &file);
}

/// `$bucket->findOne()` of the longest file up to 6 bytes.
#[track_caller]
fn find_b(bucket: &Bucket, options: &PhpArray) -> Value {
    upload_three(bucket);
    let mut options = options.clone();
    options.insert("sort", j("{'length': -1}"));
    bucket.find_one(&find_arguments().0, &options).unwrap()
}

#[track_caller]
fn assert_file_b(file: &Value) {
    let file = test_file(file);
    assert_eq!(("b", 6), (file.filename.as_str(), file.length));
}

#[test]
fn testFindOneUsesCodec() {
    let Some(bucket) = set_up("testFindOneUsesCodec") else {
        return;
    };
    assert_file_b(&find_b(&bucket, &php_array!["codec" => test_file_codec()]));
}

#[test]
fn testFindOneInheritsBucketCodec() {
    let Some(bucket) = set_up("testFindOneInheritsBucketCodec") else {
        return;
    };
    assert_file_b(&find_b(&with_file_codec(&bucket), &none()));
}

#[test]
fn testFindOneResetsInheritedBucketCodec() {
    let Some(bucket) = set_up("testFindOneResetsInheritedBucketCodec") else {
        return;
    };
    let file = find_b(&with_file_codec(&bucket), &ja("{'codec': null}"));
    assert_instance_of(BSON_DOCUMENT, &file);
    assert_equals(&Value::from("b"), &at(&file, "filename"));
    assert_equals(&Value::Int(6), &at(&file, "length"));
}

#[test]
fn testGetBucketNameWithCustomValue() {
    let Some(bucket) = set_up("testGetBucketNameWithCustomValue") else {
        return;
    };
    let custom = bucket.bucket(&ja("{'bucketName': 'custom_fs'}")).unwrap();
    assert_eq!("custom_fs", custom.bucket_name());
}

#[test]
fn testGetBucketNameWithDefaultValue() {
    let Some(bucket) = set_up("testGetBucketNameWithDefaultValue") else {
        return;
    };
    assert_eq!("fs", bucket.bucket_name());
}

#[test]
fn testGetChunksCollection() {
    let Some(bucket) = set_up("testGetChunksCollection") else {
        return;
    };
    assert_eq!("fs.chunks", bucket.chunks_collection().collection_name());
}

#[test]
fn testGetChunkSizeBytesWithCustomValue() {
    let Some(bucket) = set_up("testGetChunkSizeBytesWithCustomValue") else {
        return;
    };
    let custom = bucket.bucket(&ja("{'chunkSizeBytes': 8192}")).unwrap();
    assert_eq!(8192, custom.chunk_size_bytes());
}

#[test]
fn testGetChunkSizeBytesWithDefaultValue() {
    let Some(bucket) = set_up("testGetChunkSizeBytesWithDefaultValue") else {
        return;
    };
    assert_eq!(261_120, bucket.chunk_size_bytes());
}

#[test]
fn testGetDatabaseName() {
    let Some(bucket) = set_up("testGetDatabaseName") else {
        return;
    };
    assert_eq!(bucket.fixture.database, bucket.database_name());
}

/// `openUploadStream('filename', ['_id' => 1, 'metadata' => ['foo' => 'bar']])`.
#[track_caller]
fn upload_with_metadata(bucket: &Bucket) -> Value {
    let options = ja("{'_id': 1, 'metadata': {'foo': 'bar'}}");
    Value::Resource(bucket.open_upload_stream("filename", &options).unwrap())
}

#[test]
fn testGetFileDocumentForStreamUsesTypeMap() {
    let Some(bucket) = set_up("testGetFileDocumentForStreamUsesTypeMap") else {
        return;
    };
    let stream = upload_with_metadata(&bucket);
    let file = bucket.file_document_for_stream(&stream).unwrap();
    assert_instance_of(BSON_DOCUMENT, &file);
    let metadata = at(&file, "metadata");
    assert_equals(&bson_document(ja("{'foo': 'bar'}")), &metadata);
}

#[test]
fn testGetFileDocumentForStreamUsesCodec() {
    let Some(bucket) = set_up("testGetFileDocumentForStreamUsesCodec") else {
        return;
    };
    let bucket = with_file_codec(&bucket);
    let stream = upload_with_metadata(&bucket);
    let file = bucket.file_document_for_stream(&stream).unwrap();
    let file = test_file(&file);
    assert_eq!("filename", file.filename);
    assert_equals(&jo("{'foo': 'bar'}"), &file.metadata);
}

#[test]
fn testGetFileDocumentForStreamWithReadableStream() {
    let Some(bucket) = set_up("testGetFileDocumentForStreamWithReadableStream") else {
        return;
    };
    let options = ja("{'metadata': {'foo': 'bar'}}");
    let id = bucket
        .upload_from_stream("filename", &create_stream("foobar"), &options)
        .unwrap();
    let stream = Value::Resource(bucket.open_download_stream(&id).unwrap());
    let file = bucket.file_document_for_stream(&stream).unwrap();
    assert_equals(&id, &at(&file, "_id"));
    assert_equals(&Value::from("filename"), &at(&file, "filename"));
    assert_equals(&Value::Int(6), &at(&file, "length"));
    assert_same_document(&j("{'foo': 'bar'}"), &at(&file, "metadata"));
}

#[test]
fn testGetFileDocumentForStreamWithWritableStream() {
    let Some(bucket) = set_up("testGetFileDocumentForStreamWithWritableStream") else {
        return;
    };
    let stream = upload_with_metadata(&bucket);
    let file = bucket.file_document_for_stream(&stream).unwrap();
    assert_equals(&Value::Int(1), &at(&file, "_id"));
    assert_equals(&Value::from("filename"), &at(&file, "filename"));
    assert_same_document(&j("{'foo': 'bar'}"), &at(&file, "metadata"));
}

#[test]
fn testGetFileDocumentForStreamShouldRequireGridFSStreamResource() {
    let Some(bucket) = set_up("testGetFileDocumentForStreamShouldRequireGridFSStream") else {
        return;
    };
    for stream in invalid_grid_fs_streams() {
        expect_exception(
            bucket.file_document_for_stream(&stream),
            INVALID_ARGUMENT_EXCEPTION,
        );
    }
}

#[test]
fn testGetFileIdForStreamUsesTypeMap() {
    let Some(bucket) = set_up("testGetFileIdForStreamUsesTypeMap") else {
        return;
    };
    let options = ja("{'_id': {'x': 1}}");
    let stream = bucket.open_upload_stream("filename", &options).unwrap();
    let id = bucket.file_id_for_stream(&Value::Resource(stream)).unwrap();
    assert_instance_of(BSON_DOCUMENT, &id);
    assert_equals(&bson_document(ja("{'x': 1}")), &id);
}

#[test]
fn testGetFileIdForStreamWithReadableStream() {
    let Some(bucket) = set_up("testGetFileIdForStreamWithReadableStream") else {
        return;
    };
    let id = bucket.upload("filename", "foobar");
    assert_instance_of(OBJECT_ID, &id);
    let stream = Value::Resource(bucket.open_download_stream(&id).unwrap());
    assert_equals(&id, &bucket.file_id_for_stream(&stream).unwrap());
}

#[test]
fn testGetFileIdForStreamWithWritableStream() {
    let Some(bucket) = set_up("testGetFileIdForStreamWithWritableStream") else {
        return;
    };
    let stream = bucket
        .open_upload_stream("filename", &ja("{'_id': 1}"))
        .unwrap();
    let id = bucket.file_id_for_stream(&Value::Resource(stream)).unwrap();
    assert_equals(&Value::Int(1), &id);
}

#[test]
fn testGetFileIdForStreamShouldRequireGridFSStreamResource() {
    let Some(bucket) = set_up("testGetFileIdForStreamShouldRequireGridFSStream") else {
        return;
    };
    for stream in invalid_grid_fs_streams() {
        expect_exception(
            bucket.file_id_for_stream(&stream),
            INVALID_ARGUMENT_EXCEPTION,
        );
    }
}

#[test]
fn testGetFilesCollection() {
    let Some(bucket) = set_up("testGetFilesCollection") else {
        return;
    };
    assert_eq!("fs.files", bucket.files_collection().collection_name());
}

#[test]
fn testOpenDownloadStream() {
    let Some(bucket) = set_up("testOpenDownloadStream") else {
        return;
    };
    for (input, _) in input_data() {
        let id = bucket.upload("filename", &input);
        assert_stream_contents(&input, &bucket.open_download_stream(&id).unwrap());
    }
}

#[test]
fn testOpenDownloadStreamAndMultipleReadOperations() {
    let Some(bucket) = set_up("testOpenDownloadStreamAndMultipleReadOperations") else {
        return;
    };
    for (input, _) in input_data() {
        let id = bucket.upload("filename", &input);
        let stream = bucket.open_download_stream(&id).unwrap();
        for expected in input.as_bytes().chunks(4096) {
            assert!(expected == &*fread(&stream, 4096).unwrap().unwrap());
        }
        assert!(fclose(&stream).unwrap());
    }
}

#[test]
fn testOpenDownloadStreamShouldRequireFileToExist() {
    let Some(bucket) = set_up("testOpenDownloadStreamShouldRequireFileToExist") else {
        return;
    };
    expect_exception(
        bucket.open_download_stream(&Value::from("nonexistent-id")),
        FILE_NOT_FOUND,
    );
}

/// As upstream, this looks for an ID.
#[test]
fn testOpenDownloadStreamByNameShouldRequireFilenameToExist() {
    let Some(bucket) = set_up("testOpenDownloadStreamByNameShouldRequireFilename") else {
        return;
    };
    expect_exception(
        bucket.open_download_stream(&Value::from("nonexistent-filename")),
        FILE_NOT_FOUND,
    );
}

#[test]
fn testOpenDownloadStreamByName() {
    let Some(bucket) = set_up("testOpenDownloadStreamByName") else {
        return;
    };
    upload_revisions(&bucket, &["foo", "bar", "baz"]);
    for (options, expected) in revisions() {
        assert_file(expected, &bucket, "filename", &options);
    }
}

#[test]
fn testOpenDownloadStreamByNameShouldRequireFilenameAndRevisionToExist() {
    let Some(bucket) = set_up("testOpenDownloadStreamByNameShouldRequireRevision") else {
        return;
    };
    upload_revisions(&bucket, &["foo", "bar"]);
    for (filename, number) in NONEXISTENT_REVISIONS {
        expect_exception(
            bucket.open_download_stream_by_name(filename, &revision(number)),
            FILE_NOT_FOUND,
        );
    }
}

#[test]
fn testOpenUploadStream() {
    let Some(bucket) = set_up("testOpenUploadStream") else {
        return;
    };
    let stream = bucket.open_upload_stream("filename", &none()).unwrap();
    fwrite(&stream, b"foobar").unwrap();
    fclose(&stream).unwrap();
    assert_file("foobar", &bucket, "filename", &none());
}

#[test]
fn testOpenUploadStreamAndMultipleWriteOperations() {
    let Some(bucket) = set_up("testOpenUploadStreamAndMultipleWriteOperations") else {
        return;
    };
    for (index, (input, _)) in input_data().into_iter().enumerate() {
        let filename = format!("filename {index}");
        let stream = bucket.open_upload_stream(&filename, &none()).unwrap();
        for bytes in input.as_bytes().chunks(4096) {
            let written = fwrite(&stream, bytes).unwrap();
            assert_eq!(i64::try_from(bytes.len()).ok(), written);
        }
        assert!(fclose(&stream).unwrap());
        assert_file(&input, &bucket, &filename, &none());
    }
}

/// Renames the file "a" to `name`, and reads it with that name.
#[track_caller]
fn renames(test: &str, name: &str) {
    let Some(bucket) = set_up(test) else {
        return;
    };
    let id = bucket.upload("a", "foo");
    bucket.rename(&id, name).unwrap();
    let file = bucket.file(
        &Value::Array(php_array!["_id" => id]),
        "{'projection': {'filename': 1, '_id': 0}}",
    );
    assert_same_document(&Value::Array(php_array!["filename" => name]), &file);
    assert_file("foo", &bucket, name, &none());
}

#[test]
fn testRename() {
    renames("testRename", "b");
}

#[test]
fn testRenameUsesEqOperatorForId() {
    let Some(bucket) = set_up("testRenameUsesEqOperatorForId") else {
        return;
    };
    let id = bucket.upload("a", "foo");
    let commands = observe(|| bucket.rename(&id, "b").unwrap());
    assert_eq!(1, commands.len());
    assert_eq!("update", commands[0].started.command_name());
    assert_id_filter(&id, &commands[0].at("updates.0.q").unwrap());
}

#[test]
fn testRenameWithQueryOperatorIdDoesNotRenameAnyFile() {
    let Some(bucket) = set_up("testRenameWithQueryOperatorId") else {
        return;
    };
    if refuses_query_operator_ids(&bucket) {
        return;
    }
    bucket.upload("a", "foo");
    expect_exception(
        bucket.rename(&query_operator_id(), "injected"),
        FILE_NOT_FOUND,
    );
    let injected = bucket.find_one(&j("{'filename': 'injected'}"), &none());
    assert!(injected.unwrap().is_null());
}

#[test]
fn testRenameShouldNotRequireFileToBeModified() {
    renames("testRenameShouldNotRequireFileToBeModified", "a");
}

#[test]
fn testRenameShouldRequireFileToExist() {
    let Some(bucket) = set_up("testRenameShouldRequireFileToExist") else {
        return;
    };
    expect_exception(
        bucket.rename(&Value::from("nonexistent-id"), "b"),
        FILE_NOT_FOUND,
    );
}

#[test]
fn testRenameByName() {
    let Some(bucket) = set_up("testRenameByName") else {
        return;
    };
    upload_revisions(&bucket, &["foo", "foo", "foo"]);
    bucket.rename_by_name("filename", "newname").unwrap();
    let old = bucket.find_one(&j("{'filename': 'filename'}"), &none());
    assert!(old.unwrap().is_null(), "No file has the old name");
    assert_file("foo", &bucket, "newname", &none());
}

#[test]
fn testRenameByNameShouldRequireFileToExist() {
    let Some(bucket) = set_up("testRenameByNameShouldRequireFileToExist") else {
        return;
    };
    expect_exception(
        bucket.rename_by_name("nonexistent-name", "b"),
        FILE_NOT_FOUND,
    );
}

#[test]
fn testUploadFromStream() {
    let Some(bucket) = set_up("testUploadFromStream") else {
        return;
    };
    let options = ja("{'_id': 'custom-id', 'chunkSizeBytes': 2, 'metadata': {'foo': 'bar'}}");
    let id = bucket
        .upload_from_stream("filename", &create_stream("foobar"), &options)
        .unwrap();
    bucket.assert_counts(1, 3);
    assert_equals(&Value::from("custom-id"), &id);
    let file = bucket.file(&Value::Array(php_array!["_id" => id]), "[]");
    assert_same_document(&j("{'foo': 'bar'}"), &at(&file, "metadata"));
}

#[test]
fn testUploadFromStreamShouldRequireSourceStream() {
    let Some(bucket) = set_up("testUploadFromStreamShouldRequireSourceStream") else {
        return;
    };
    for source in invalid_stream_values() {
        expect_exception(
            bucket.upload_from_stream("filename", &source, &none()),
            INVALID_ARGUMENT_EXCEPTION,
        );
    }
}

#[test]
fn testUploadingAnEmptyFile() {
    let Some(bucket) = set_up("testUploadingAnEmptyFile") else {
        return;
    };
    let id = bucket.upload("filename", "");
    let destination = create_stream("");
    bucket.download_to_stream(&id, &destination).unwrap();
    assert_stream_contents("", resource(&destination));
    bucket.assert_counts(1, 0);
    let file = bucket.file(
        &Value::Array(php_array!["_id" => id]),
        "{'projection': {'length': 1, '_id': 0}}",
    );
    assert_same_document(&j("{'length': 0}"), &file);
}

/// If the index of the collection exists and is unique (`ListIndexes`).
fn index(bucket: &GridFs, collection: &str, name: &str) -> Option<bool> {
    ListIndexes::new(&bucket.fixture.database, collection, &none())
        .unwrap()
        .execute(&bucket.fixture.manager)
        .unwrap()
        .iter()
        .find(|index| index.name() == name)
        .map(php2rs_mongodb_mongodb::model::IndexInfo::is_unique)
}

const FILES_INDEX: &str = "filename_1_uploadDate_1";
const CHUNKS_INDEX: &str = "files_id_1_n_1";

#[test]
fn testUploadingFirstFileCreatesIndexes() {
    let Some(bucket) = set_up("testUploadingFirstFileCreatesIndexes") else {
        return;
    };
    bucket.upload("filename", "foo");
    assert_eq!(Some(false), index(&bucket, "fs.files", FILES_INDEX));
    assert_eq!(Some(true), index(&bucket, "fs.chunks", CHUNKS_INDEX));
}

#[test]
fn testExistingIndexIsReused() {
    let Some(bucket) = set_up("testExistingIndexIsReused") else {
        return;
    };
    // Other numeric types than those of the library.
    bucket
        .files
        .create_index(
            &j("{'filename': 1.0, 'uploadDate': 1}"),
            &ja("{'name': 'test'}"),
        )
        .unwrap();
    bucket
        .chunks
        .create_index(
            &j("{'files_id': 1.0, 'n': 1}"),
            &ja("{'name': 'test', 'unique': true}"),
        )
        .unwrap();
    assert_eq!(Some(false), index(&bucket, "fs.files", "test"));
    assert_eq!(Some(true), index(&bucket, "fs.chunks", "test"));

    bucket.upload("filename", "foo");
    assert_eq!(None, index(&bucket, "fs.files", FILES_INDEX));
    assert_eq!(None, index(&bucket, "fs.chunks", CHUNKS_INDEX));
}

/// The message is `$before`, a name `gridfs://<database>/<collection>/<id>`,
/// and `$after`.
#[track_caller]
fn assert_stream_failure(result: Result<(), Thrown>, before: &str, after: &str) {
    let thrown = expect_exception(result, STREAM);
    let message = thrown.message.to_string_lossy();
    let path = message
        .strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after))
        .unwrap_or_else(|| panic!("{message}"));
    assert_eq!(5, path.split('/').count(), "{path}");
    assert!(path.starts_with("gridfs://"), "{path}");
}

/// `fopen('php://temp', 'r')`.
fn read_only_stream() -> Value {
    Value::Resource(open("php://temp", "r"))
}

#[test]
fn testDownloadToStreamFails() {
    let Some(bucket) = set_up("testDownloadToStreamFails") else {
        return;
    };
    let id = j("{'foo': 'bar'}");
    bucket
        .upload_from_stream(
            "filename",
            &create_stream("foo"),
            &php_array!["_id" => id.clone()],
        )
        .unwrap();
    assert_stream_failure(
        bucket.download_to_stream(&id, &read_only_stream()),
        "Downloading file from \"",
        "\" to \"php://temp\" failed. GridFS identifier: \"{ \"_id\" : { \"foo\" : \"bar\" } }\"",
    );
}

#[test]
fn testDownloadToStreamByNameFails() {
    let Some(bucket) = set_up("testDownloadToStreamByNameFails") else {
        return;
    };
    bucket.upload("filename", "foo");
    assert_stream_failure(
        bucket.download_to_stream_by_name("filename", &read_only_stream(), &none()),
        "Downloading file from \"",
        "\" to \"php://temp\" failed. GridFS filename: \"filename\"",
    );
}

#[test]
fn testUploadFromStreamFails() {
    let Some(bucket) = set_up("testUploadFromStreamFails") else {
        return;
    };
    UnusableStream::register();
    let source = Value::Resource(open("unusable://temp", "w"));
    let result = bucket.upload_from_stream("filename", &source, &none());
    assert_stream_failure(
        result.map(drop),
        "Uploading file from \"unusable://temp\" to \"",
        "\" failed. GridFS filename: \"filename\"",
    );
}

/// `hello.txt` has 14 bytes.
#[track_caller]
fn assert_hello(bucket: &GridFs) {
    let file = bucket.file(&j("{'filename': 'hello.txt'}"), "[]");
    assert!(!file.is_null());
    assert_equals(&Value::Int(14), &at(&file, "length"));
}

/// PHP closes the stream when the process ends, Rust when the last handle
/// is dropped.
#[test]
fn testDanglingOpenWritableStream() {
    let Some(bucket) = set_up("testDanglingOpenWritableStream") else {
        return;
    };
    let stream = bucket.open_upload_stream("hello.txt", &none()).unwrap();
    fwrite(&stream, b"Hello MongoDB!").unwrap();
    drop(stream);
    assert_hello(&bucket);
}

#[test]
fn testDanglingOpenWritableStreamWithGlobalStreamWrapperAlias() {
    let Some(bucket) = set_up("testDanglingOpenWritableStreamWithAlias") else {
        return;
    };
    bucket
        .register_global_stream_wrapper_alias("alias")
        .unwrap();
    let stream = open("gridfs://alias/hello.txt", "w");
    fwrite(&stream, b"Hello MongoDB!").unwrap();
    drop(stream);
    assert_hello(&bucket);
}

#[track_caller]
fn assert_collection_wrapper(context: &PhpArray) {
    let wrapper = context.get(&Key::from("collectionWrapper")).unwrap();
    assert!(
        wrapper
            .as_object()
            .is_some_and(|object| object.downcast_ref::<CollectionWrapper>().is_some())
    );
}

#[test]
fn testResolveStreamContextForRead() {
    let Some(bucket) = set_up("testResolveStreamContextForRead") else {
        return;
    };
    bucket.upload("filename", "foobar");
    let context = bucket
        .resolve_stream_context(b"gridfs://bucket/filename", b"rb", &none())
        .unwrap();
    assert_collection_wrapper(&context);
    let file = context.get(&Key::from("file")).unwrap();
    assert_instance_of(OBJECT_ID, &get(file, "_id").unwrap());
    assert_equals(&Value::from("filename"), &get(file, "filename").unwrap());
}

#[test]
fn testResolveStreamContextForWrite() {
    let Some(bucket) = set_up("testResolveStreamContextForWrite") else {
        return;
    };
    let context = bucket
        .resolve_stream_context(b"gridfs://bucket/filename", b"wb", &none())
        .unwrap();
    assert_collection_wrapper(&context);
    let filename = context.get(&Key::from("filename")).unwrap();
    assert_equals(&Value::from("filename"), filename);
    let options = context.get(&Key::from("options")).unwrap();
    assert_equals(&j("{'chunkSizeBytes': 261120}"), options);
}
