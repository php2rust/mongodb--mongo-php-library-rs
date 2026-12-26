//! Upstream: mongodb/mongodb tests/GridFS/ReadableStreamFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::exception::INVALID_ARGUMENT_EXCEPTION;
use php2rs_mongodb_mongodb::gridfs::ReadableStream;

use super::fixture::*;
use crate::support::*;

/// `setUp()`.
fn set_up(test: &str) -> Option<GridFs> {
    let bucket = grid_fs(&format!("ReadableStreamFunctionalTest::{test}"))?;
    let files = "[
        {'_id': 'length-0', 'length': 0, 'chunkSize': 4},
        {'_id': 'length-0-with-empty-chunk', 'length': 0, 'chunkSize': 4},
        {'_id': 'length-2', 'length': 2, 'chunkSize': 4},
        {'_id': 'length-8', 'length': 8, 'chunkSize': 4},
        {'_id': 'length-10', 'length': 10, 'chunkSize': 4}
    ]";
    bucket
        .files
        .insert_many(&ja(files), &PhpArray::new())
        .unwrap();
    let chunks = [
        (1, "length-0-with-empty-chunk", 0, ""),
        (2, "length-2", 0, "ab"),
        (3, "length-8", 0, "abcd"),
        (4, "length-8", 1, "efgh"),
        (5, "length-10", 0, "abcd"),
        (6, "length-10", 1, "efgh"),
        (7, "length-10", 2, "ij"),
    ];
    let chunks = chunks.map(|(id, files_id, n, data)| {
        Value::Array(php_array![
            "_id" => Value::Int(id),
            "files_id" => files_id,
            "n" => Value::Int(n),
            "data" => binary(data),
        ])
    });
    bucket
        .chunks
        .insert_many(&PhpArray::list(chunks), &PhpArray::new())
        .unwrap();
    Some(bucket)
}

/// `new ReadableStream($this->collectionWrapper, $fileDocument)` of the file
/// with the ID.
fn stream(bucket: &GridFs, id: &str) -> ReadableStream {
    let wrapper = bucket.collection_wrapper();
    let file = wrapper.find_file_by_id(&Value::from(id)).unwrap();
    ReadableStream::new(wrapper, file).unwrap()
}

#[track_caller]
fn assert_reads(expected: &str, stream: &mut ReadableStream, length: i64) {
    let bytes = stream.read_bytes(length).unwrap();
    assert_eq!(expected, String::from_utf8(bytes).unwrap());
}

#[test]
fn testGetFile() {
    let Some(bucket) = set_up("testGetFile") else {
        return;
    };
    let file = jo("{'_id': null, 'chunkSize': 1, 'length': 0}");
    let stream = ReadableStream::new(bucket.collection_wrapper(), file.clone()).unwrap();
    assert!(same(&file, stream.file()));
}

#[test]
fn testConstructorFileDocumentChecks() {
    let Some(bucket) = set_up("testConstructorFileDocumentChecks") else {
        return;
    };
    let file = |chunk_size, length| {
        obj(php_array![
            "_id" => 1_i64,
            "chunkSize" => chunk_size,
            "length" => length,
        ])
    };
    let mut files: Vec<Value> = invalid_integer_values(false)
        .into_iter()
        .map(|value| file(value, Value::Int(0)))
        .collect();
    files.extend(
        invalid_integer_values(false)
            .into_iter()
            .map(|value| file(Value::Int(1), value)),
    );
    files.extend([
        file(Value::Int(0), Value::Int(0)),
        file(Value::Int(1), Value::Int(-1)),
        jo("{'chunkSize': 1, 'length': 0}"),
    ]);
    for file in files {
        expect_exception(
            ReadableStream::new(bucket.collection_wrapper(), file),
            CORRUPT_FILE,
        );
    }
}

/// `provideFileIdAndExpectedBytes()`.
const FILE_IDS_AND_BYTES: [(&str, i64, &str); 20] = [
    ("length-0", 0, ""),
    ("length-0", 2, ""),
    ("length-0-with-empty-chunk", 0, ""),
    ("length-0-with-empty-chunk", 2, ""),
    ("length-2", 0, ""),
    ("length-2", 2, "ab"),
    ("length-2", 4, "ab"),
    ("length-8", 0, ""),
    ("length-8", 2, "ab"),
    ("length-8", 4, "abcd"),
    ("length-8", 6, "abcdef"),
    ("length-8", 8, "abcdefgh"),
    ("length-8", 10, "abcdefgh"),
    ("length-10", 0, ""),
    ("length-10", 2, "ab"),
    ("length-10", 4, "abcd"),
    ("length-10", 6, "abcdef"),
    ("length-10", 8, "abcdefgh"),
    ("length-10", 10, "abcdefghij"),
    ("length-10", 12, "abcdefghij"),
];

#[test]
fn testReadBytes() {
    let Some(bucket) = set_up("testReadBytes") else {
        return;
    };
    for (id, length, expected) in FILE_IDS_AND_BYTES {
        assert_reads(expected, &mut stream(&bucket, id), length);
    }
}

#[test]
fn testReadBytesCalledMultipleTimes() {
    let Some(bucket) = set_up("testReadBytesCalledMultipleTimes") else {
        return;
    };
    for (id, length, expected) in FILE_IDS_AND_BYTES {
        let mut stream = stream(&bucket, id);
        for index in 0..usize::try_from(length).unwrap() {
            let byte = expected.get(index..=index).unwrap_or_default();
            assert_reads(byte, &mut stream, 1);
        }
    }
}

#[test]
fn testReadBytesWithMissingChunk() {
    let Some(bucket) = set_up("testReadBytesWithMissingChunk") else {
        return;
    };
    bucket
        .chunks
        .delete_one(&j("{'files_id': 'length-10', 'n': 2}"), &PhpArray::new())
        .unwrap();
    expect_exception_message(
        stream(&bucket, "length-10").read_bytes(10),
        CORRUPT_FILE,
        "Chunk not found for index \"2\"",
    );
}

#[test]
fn testReadBytesWithUnexpectedChunkIndex() {
    let Some(bucket) = set_up("testReadBytesWithUnexpectedChunkIndex") else {
        return;
    };
    bucket
        .chunks
        .delete_one(&j("{'files_id': 'length-10', 'n': 1}"), &PhpArray::new())
        .unwrap();
    expect_exception_message(
        stream(&bucket, "length-10").read_bytes(10),
        CORRUPT_FILE,
        "Expected chunk to have index \"1\" but found \"2\"",
    );
}

#[test]
fn testReadBytesWithUnexpectedChunkSize() {
    let Some(bucket) = set_up("testReadBytesWithUnexpectedChunkSize") else {
        return;
    };
    bucket
        .chunks
        .update_one(
            &j("{'files_id': 'length-10', 'n': 2}"),
            &jv("{'$set': {'data': '?0'}}", &[binary("i")]),
            &PhpArray::new(),
        )
        .unwrap();
    expect_exception_message(
        stream(&bucket, "length-10").read_bytes(10),
        CORRUPT_FILE,
        "Expected chunk to have size \"2\" but found \"1\"",
    );
}

#[test]
fn testReadBytesWithNegativeLength() {
    let Some(bucket) = set_up("testReadBytesWithNegativeLength") else {
        return;
    };
    expect_exception(
        stream(&bucket, "length-0").read_bytes(-1),
        INVALID_ARGUMENT_EXCEPTION,
    );
}

#[test]
fn testSeekBeforeReading() {
    let Some(bucket) = set_up("testSeekBeforeReading") else {
        return;
    };
    let mut stream = stream(&bucket, "length-10");
    stream.seek(8).unwrap();
    assert_reads("ij", &mut stream, 2);
}

#[test]
fn testSeekOutOfRange() {
    let Some(bucket) = set_up("testSeekOutOfRange") else {
        return;
    };
    expect_exception_message(
        stream(&bucket, "length-10").seek(11),
        INVALID_ARGUMENT_EXCEPTION,
        "$offset must be >= 0 and <= 10; given: 11",
    );
}

/// Reads `first`, then seeks and reads again: with only `commands`.
#[track_caller]
fn seeks(test: &str, first: &str, commands: &[&str], seeks: &[(i64, i64, &str)]) {
    let Some(bucket) = set_up(test) else {
        return;
    };
    for &(offset, length, expected) in seeks {
        let mut stream = stream(&bucket, "length-10");
        assert_reads(first, &mut stream, i64::try_from(first.len()).unwrap());
        let observed = observe(|| {
            stream.seek(offset).unwrap();
            assert_reads(expected, &mut stream, length);
        });
        let observed: Vec<_> = observed
            .iter()
            .map(|command| command.started.command_name())
            .collect();
        assert_eq!(commands, observed);
    }
}

/// Reads first to the last chunk.
#[test]
fn testSeekPreviousChunk() {
    seeks(
        "testSeekPreviousChunk",
        "abcdefghij",
        &["find"],
        &[
            (0, 4, "abcd"),
            (2, 4, "cdef"),
            (4, 4, "efgh"),
            (6, 4, "ghij"),
        ],
    );
}

/// Reads first to the middle chunk.
#[test]
fn testSeekSameChunk() {
    seeks(
        "testSeekSameChunk",
        "abcdef",
        &[],
        &[(4, 4, "efgh"), (6, 4, "ghij")],
    );
}

/// Reads first from the first chunk.
#[test]
fn testSeekSubsequentChunk() {
    seeks(
        "testSeekSubsequentChunk",
        "a",
        &[],
        &[(4, 4, "efgh"), (6, 4, "ghij"), (8, 2, "ij")],
    );
}
