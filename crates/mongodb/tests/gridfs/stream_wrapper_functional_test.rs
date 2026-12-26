//! Upstream: mongodb/mongodb tests/GridFS/StreamWrapperFunctionalTest.php

use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use php2rs_compatibility_tools::value::stream::{
    Resource, SEEK_CUR, SEEK_END, SEEK_SET, fclose, feof, fopen_with_context, fread, fseek, fstat,
    fwrite, stream_context_create, stream_get_contents,
};
use php2rs_compatibility_tools::value::stream_files::{
    copy, file_exists, file_put_contents, filemtime, filesize, filetype, is_dir, is_file, is_link,
    rename, unlink,
};
use php2rs_compatibility_tools::value::stream_wrapper::file_get_contents;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_ext_mongodb::bson::UtcDateTime;

use super::fixture::*;
use crate::support::*;

const PATH: &str = "gridfs://bucket/filename";

/// `setUp()`. The alias "bucket" belongs to the thread, so each test has its
/// own.
fn set_up(test: &str) -> Option<GridFs> {
    let bucket = grid_fs(&format!("StreamWrapperFunctionalTest::{test}"))?;
    let date = UtcDateTime::from_millis(1_484_202_200_000).object();
    let file = "{'_id': 'length-10', 'length': 10, 'chunkSize': 4, 'uploadDate': '?0'}";
    bucket
        .files
        .insert_one(&jv(file, &[date]), &PhpArray::new())
        .unwrap();
    let chunks = "[
        {'_id': 1, 'files_id': 'length-10', 'n': 0, 'data': '?0'},
        {'_id': 2, 'files_id': 'length-10', 'n': 1, 'data': '?1'},
        {'_id': 3, 'files_id': 'length-10', 'n': 2, 'data': '?2'}
    ]";
    bucket
        .chunks
        .insert_many(
            &jav(chunks, &["abcd", "efgh", "ij"].map(binary)),
            &PhpArray::new(),
        )
        .unwrap();
    Some(bucket)
}

/// `setUp()`, and the alias "bucket".
fn set_up_alias(test: &str) -> Option<GridFs> {
    let bucket = set_up(test)?;
    bucket
        .register_global_stream_wrapper_alias("bucket")
        .unwrap();
    Some(bucket)
}

fn download(bucket: &GridFs) -> Resource {
    bucket
        .open_download_stream(&Value::from("length-10"))
        .unwrap()
}

fn upload_stream(bucket: &GridFs) -> Resource {
    bucket
        .open_upload_stream("filename", &PhpArray::new())
        .unwrap()
}

#[track_caller]
fn assert_reads(expected: &str, stream: &Resource, length: i64) {
    let bytes = fread(stream, length).unwrap().unwrap();
    assert_eq!(expected, bytes.to_string_lossy());
}

/// `assertSame(6, fwrite($stream, 'foobar'))`.
#[track_caller]
fn write_foobar(stream: &Resource) {
    assert_eq!(Some(6), fwrite(stream, b"foobar").unwrap());
}

/// `file_put_contents($path, $data)`.
#[track_caller]
fn put(path: &str, data: &str) {
    let written = file_put_contents(path.as_bytes(), data.as_bytes(), 0, None);
    assert_eq!(i64::try_from(data.len()).ok(), thrown(written).unwrap());
}

/// `assertSame($expected, file_get_contents($path))`.
#[track_caller]
fn assert_contents(expected: &str, path: &str) {
    let contents = thrown(file_get_contents(path.as_bytes(), None, 0, None)).unwrap();
    assert_eq!(expected, contents.unwrap().to_string_lossy());
}

#[track_caller]
fn exists(path: &str) -> bool {
    thrown(file_exists(path.as_bytes())).unwrap()
}

/// The fields of `fstat($stream)` with a number and a name.
#[track_caller]
fn assert_stat(stream: &Resource, expected: &[(i64, &str, i64)]) {
    let stat = fstat(stream).unwrap().unwrap();
    for &(index, name, value) in expected {
        for key in [Key::Int(index), Key::from(name)] {
            assert_equals(&Value::Int(value), stat.get(&key).unwrap());
        }
    }
}

const READABLE_STAT: [(i64, &str, i64); 5] = [
    (2, "mode", 0o100_444),
    (7, "size", 10),
    (9, "mtime", 1_484_202_200),
    (10, "ctime", 1_484_202_200),
    (11, "blksize", 4),
];

#[test]
fn testReadableStreamClose() {
    let Some(bucket) = set_up("testReadableStreamClose") else {
        return;
    };
    assert!(fclose(&download(&bucket)).unwrap());
}

#[test]
fn testReadableStreamEof() {
    let Some(bucket) = set_up("testReadableStreamEof") else {
        return;
    };
    let stream = download(&bucket);
    assert!(!feof(&stream).unwrap());
    assert_stream_contents("abcdefghij", &stream);
    assert!(feof(&stream).unwrap());
}

#[test]
fn testReadableStreamRead() {
    let Some(bucket) = set_up("testReadableStreamRead") else {
        return;
    };
    let stream = download(&bucket);
    assert_reads("abc", &stream, 3);
    assert_reads("defghij", &stream, 10);
    assert_reads("", &stream, 3);
}

#[test]
fn testReadableStreamSeek() {
    let Some(bucket) = set_up("testReadableStreamSeek") else {
        return;
    };
    let stream = download(&bucket);
    let seek = |offset, whence| fseek(&stream, offset, whence).unwrap();

    assert_eq!(0, seek(2, SEEK_SET));
    assert_reads("cde", &stream, 3);
    assert_eq!(0, seek(10, SEEK_SET));
    assert_reads("", &stream, 3);
    assert_eq!(-1, seek(-1, SEEK_SET));
    assert_eq!(-1, seek(11, SEEK_SET));

    assert_eq!(0, seek(-5, SEEK_CUR));
    assert_reads("fgh", &stream, 3);
    assert_eq!(0, seek(1, SEEK_CUR));
    assert_reads("j", &stream, 3);
    assert_eq!(-1, seek(1, SEEK_CUR));
    assert_eq!(-1, seek(-11, SEEK_CUR));

    assert_eq!(0, seek(0, SEEK_END));
    assert_reads("", &stream, 3);
    assert_eq!(0, seek(-8, SEEK_END));
    assert_reads("cde", &stream, 3);
    assert_eq!(-1, seek(-11, SEEK_END));
    assert_eq!(-1, seek(1, SEEK_END));
}

#[test]
fn testReadableStreamStat() {
    let Some(bucket) = set_up("testReadableStreamStat") else {
        return;
    };
    assert_stat(&download(&bucket), &READABLE_STAT);
}

#[test]
fn testReadableStreamWrite() {
    let Some(bucket) = set_up("testReadableStreamWrite") else {
        return;
    };
    assert_eq!(Some(0), fwrite(&download(&bucket), b"foobar").unwrap());
}

#[test]
fn testWritableStreamClose() {
    let Some(bucket) = set_up("testWritableStreamClose") else {
        return;
    };
    let stream = upload_stream(&bucket);
    write_foobar(&stream);
    assert!(fclose(&stream).unwrap());
    let stream = bucket.open_download_stream_by_name("filename", &PhpArray::new());
    assert_stream_contents("foobar", &stream.unwrap());
}

#[test]
fn testWritableStreamEof() {
    let Some(bucket) = set_up("testWritableStreamEof") else {
        return;
    };
    let stream = upload_stream(&bucket);
    assert!(!feof(&stream).unwrap());
    write_foobar(&stream);
    assert!(!feof(&stream).unwrap());
}

#[test]
fn testWritableStreamRead() {
    let Some(bucket) = set_up("testWritableStreamRead") else {
        return;
    };
    let stream = upload_stream(&bucket);
    assert_reads("", &stream, 8192);
    write_foobar(&stream);
    assert_reads("", &stream, 8192);
}

#[test]
fn testWritableStreamSeek() {
    let Some(bucket) = set_up("testWritableStreamSeek") else {
        return;
    };
    let stream = upload_stream(&bucket);
    write_foobar(&stream);
    for (expected, offset, whence) in [
        (-1, 0, SEEK_SET),
        (-1, 7, SEEK_SET),
        (0, 6, SEEK_SET),
        (0, 0, SEEK_CUR),
        (-1, -1, SEEK_CUR),
        (-1, 1, SEEK_CUR),
        (0, 0, SEEK_END),
        (-1, -1, SEEK_END),
        (-1, 1, SEEK_END),
    ] {
        let actual = fseek(&stream, offset, whence).unwrap();
        assert_eq!(expected, actual, "{offset}, {whence}");
    }
}

#[test]
fn testWritableStreamStatBeforeSaving() {
    let Some(bucket) = set_up("testWritableStreamStatBeforeSaving") else {
        return;
    };
    let options = ja("{'chunkSizeBytes': 1024}");
    let stream = bucket.open_upload_stream("filename", &options).unwrap();
    let expected = [
        (2, "mode", 0o100_222),
        (7, "size", 0),
        (9, "mtime", 0),
        (10, "ctime", 0),
        (11, "blksize", 1024),
    ];
    assert_stat(&stream, &expected);
    write_foobar(&stream);
    assert_stat(&stream, &[(7, "size", 6)]);
}

#[test]
fn testWritableStreamStatAfterSaving() {
    let Some(bucket) = set_up("testWritableStreamStatAfterSaving") else {
        return;
    };
    assert_stat(&download(&bucket), &READABLE_STAT);
}

#[test]
fn testWritableStreamWrite() {
    let Some(bucket) = set_up("testWritableStreamWrite") else {
        return;
    };
    write_foobar(&upload_stream(&bucket));
}

#[test]
fn testStreamWithContextResolver() {
    let Some(bucket) = set_up_alias("testStreamWithContextResolver") else {
        return;
    };
    for filename in [
        "filename",
        "path/to/filename.txt",
        // A question mark can be used in a file name.
        "file%20name?foo=bar",
    ] {
        let url = format!("gridfs://bucket/{filename}");
        let stream = open(&url, "wb");
        write_foobar(&stream);
        assert!(fclose(&stream).unwrap());

        let filter = jv("{'filename': '?0'}", &[Value::from(filename)]);
        assert!(!bucket.file(&filter, "[]").is_null());

        let stream = open(&url, "rb");
        assert_reads("foobar", &stream, 10);
        assert!(fclose(&stream).unwrap());
    }
}

#[test]
fn testFilePutAndGetContents() {
    let Some(bucket) = set_up_alias("testFilePutAndGetContents") else {
        return;
    };
    let path = "gridfs://bucket/path/to/filename";
    put(path, "foobar");
    let file = bucket.file(&j("{'filename': 'path/to/filename'}"), "[]");
    assert!(!file.is_null());
    assert_contents("foobar", path);
}

#[test]
fn testEmptyFilename() {
    let Some(bucket) = set_up_alias("testEmptyFilename") else {
        return;
    };
    let path = "gridfs://bucket";
    put(path, "foobar");
    assert!(!bucket.file(&j("{'filename': ''}"), "[]").is_null());
    assert_contents("foobar", path);
}

#[test]
fn testOpenSpecificRevision() {
    let Some(_bucket) = set_up_alias("testOpenSpecificRevision") else {
        return;
    };
    let path = "gridfs://bucket/path/to/filename";
    // The revisions must have different upload dates.
    for version in ["version 0", "version 1", "version 2"] {
        put(path, version);
        sleep(Duration::from_millis(2));
    }
    let open = |revision: i64| {
        let options = php_array!["gridfs" => php_array!["revision" => revision]];
        let context = stream_context_create(&options).unwrap();
        thrown(fopen_with_context(path.as_bytes(), b"r", Some(&context)))
    };
    let stream = open(-2).unwrap().unwrap();
    let contents = stream_get_contents(&stream, None, -1).unwrap().unwrap();
    assert_eq!("version 1", contents.to_string_lossy());
    fclose(&stream).unwrap();

    expect_exception_message(
        open(10),
        FILE_NOT_FOUND,
        "File with name \"path/to/filename\" and revision \"10\" not found in \"gridfs://bucket/path/to/filename\"",
    );
}

#[test]
fn testFileNoFoundWithContextResolver() {
    let Some(_bucket) = set_up_alias("testFileNoFoundWithContextResolver") else {
        return;
    };
    expect_exception_message(
        thrown(fopen_with_context(PATH.as_bytes(), b"r", None)),
        FILE_NOT_FOUND,
        "File with name \"filename\" and revision \"-1\" not found in \"gridfs://bucket/filename\"",
    );
}

#[test]
fn testFileNoFoundWithoutDefaultResolver() {
    let Some(_bucket) = set_up("testFileNoFoundWithoutDefaultResolver") else {
        return;
    };
    expect_exception_message(
        thrown(fopen_with_context(PATH.as_bytes(), b"w", None)),
        LOGIC,
        "GridFS stream wrapper has no bucket alias: \"bucket\"",
    );
}

#[test]
fn testFileStats() {
    let Some(_bucket) = set_up_alias("testFileStats") else {
        return;
    };
    let path = PATH.as_bytes();
    let time = || {
        let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        i64::try_from(elapsed.as_secs()).unwrap()
    };
    assert!(!exists(PATH));
    assert!(!thrown(is_file(path)).unwrap());

    let before = time();
    put(PATH, "foobar");

    assert!(exists(PATH));
    assert_eq!(Some("file"), thrown(filetype(path)).unwrap());
    assert!(thrown(is_file(path)).unwrap());
    assert!(!thrown(is_dir(path)).unwrap());
    assert!(!thrown(is_link(path)).unwrap());
    assert_eq!(Some(6), thrown(filesize(path)).unwrap());
    let modified = thrown(filemtime(path)).unwrap().unwrap();
    assert!((before..=time()).contains(&modified));
}

#[test]
fn testCopy() {
    let Some(_bucket) = set_up_alias("testCopy") else {
        return;
    };
    let to = format!("{PATH}.copy");
    put(PATH, "foobar");
    assert!(thrown(copy(PATH.as_bytes(), to.as_bytes(), None)).unwrap());
    assert_contents("foobar", &to);
    assert_contents("foobar", PATH);
}

#[test]
fn testRenameAllRevisions() {
    let Some(_bucket) = set_up_alias("testRenameAllRevisions") else {
        return;
    };
    let to = format!("{PATH}.renamed");
    let rename = || thrown(rename(PATH.as_bytes(), to.as_bytes(), None));
    for _ in 0..3 {
        put(PATH, "foobar");
    }
    assert!(rename().unwrap());
    assert!(exists(&to));
    assert!(!exists(PATH));
    assert_contents("foobar", &to);
    expect_exception_message(
        rename(),
        FILE_NOT_FOUND,
        "File with name \"gridfs://bucket/filename\" not found",
    );
}

#[test]
fn testRenameSameFilename() {
    let Some(_bucket) = set_up_alias("testRenameSameFilename") else {
        return;
    };
    put(PATH, "foobar");
    assert!(thrown(rename(PATH.as_bytes(), PATH.as_bytes(), None)).unwrap());
    assert!(exists(PATH));
    assert_contents("foobar", PATH);

    let missing = b"gridfs://bucket/missing";
    expect_exception_message(
        thrown(rename(missing, missing, None)),
        FILE_NOT_FOUND,
        "File with name \"gridfs://bucket/missing\" not found",
    );
}

#[test]
fn testRenamePathMismatch() {
    let Some(_bucket) = set_up("testRenamePathMismatch") else {
        return;
    };
    expect_exception_message(
        thrown(rename(PATH.as_bytes(), b"gridfs://other/newname", None)),
        LOGIC,
        "Cannot rename \"gridfs://bucket/filename\" to \"gridfs://other/newname\" because they are not in the same GridFS bucket.",
    );
}

#[test]
fn testUnlinkAllRevisions() {
    let Some(_bucket) = set_up_alias("testUnlinkAllRevisions") else {
        return;
    };
    let path = "gridfs://bucket/path/to/filename";
    put(path, "version 0");
    put(path, "version 1");
    assert!(thrown(unlink(path.as_bytes(), None)).unwrap());
    assert!(!exists(path));
    expect_exception_message(
        thrown(unlink(path.as_bytes(), None)),
        FILE_NOT_FOUND,
        "File with name \"gridfs://bucket/path/to/filename\" not found",
    );
}
