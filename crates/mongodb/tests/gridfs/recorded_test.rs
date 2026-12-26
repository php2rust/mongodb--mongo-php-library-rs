//! Random operations on buckets, streams and the names of the stream
//! wrapper, recorded from mongodb/mongodb on PHP 8.4.27
//! (`tests/data/gridfs.json`, `oracle/recorders/gridfs.php`).
//!
//! Upstream: none

use std::collections::HashMap;
use std::fmt::Write as _;
use std::thread::sleep;
use std::time::Duration;
use std::{env, fs, slice};

use php2rs_compatibility_tools::value::error_handler::collect;
use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::stream::{
    Resource, fclose, feof, fopen_with_context, fread, fseek, fstat, ftell, fwrite,
    stream_context_create, stream_get_contents,
};
use php2rs_compatibility_tools::value::stream_files::{
    copy, file_exists, file_put_contents, filesize, filetype, is_dir, is_file, rename, unlink,
};
use php2rs_compatibility_tools::value::stream_wrapper::file_get_contents;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, json, php_array};
use php2rs_ext_mongodb::bson::{Document, ObjectId};
use php2rs_mongodb_mongodb::gridfs::Bucket;

use super::fixture::*;
use crate::support::*;

fn arrays() -> PhpArray {
    ja("{'root': 'array', 'document': 'array', 'array': 'array'}")
}

/// The PHP value of the extended JSON of an argument.
///
/// Only the types that the recorder uses: `$oid`, `$numberLong` and one
/// `$binary`.
fn argument(json: &Value) -> Value {
    let Value::Array(array) = json else {
        return json.clone();
    };
    if let Some(id) = array.get(&Key::from("$oid")) {
        return ObjectId::parse(text(id).as_bytes()).unwrap().object();
    }
    if let Some(number) = array.get(&Key::from("$numberLong")) {
        return Value::Int(text(number).parse().unwrap());
    }
    if array.get(&Key::from("$binary")).is_some() {
        return binary("ab");
    }
    let values = array
        .iter()
        .map(|(key, value)| (key.clone(), argument(value)));
    Value::Array(values.collect())
}

fn array(json: &Value) -> PhpArray {
    match argument(json) {
        Value::Array(array) => array,
        other => panic!("{other:?}"),
    }
}

/// The values of a list.
fn list(json: &Value) -> Vec<Value> {
    array_values(json).collect()
}

fn array_values(json: &Value) -> impl Iterator<Item = Value> {
    let Value::Array(array) = json else {
        panic!("{json:?} is not a list");
    };
    array.iter().map(|(_, value)| value.clone())
}

fn text(json: &Value) -> &str {
    match json {
        Value::String(text) => std::str::from_utf8(text).unwrap(),
        other => panic!("{other:?} is not a string"),
    }
}

fn int(json: &Value) -> i64 {
    match json {
        Value::Int(number) => *number,
        other => panic!("{other:?} is not an integer"),
    }
}

/// The text without the names and the IDs that each run has.
fn stable(text: &str, database: &str) -> String {
    let text = text.replace(database, "DB");
    let mut result = String::new();
    let mut rest = text.as_str();
    while let Some(first) = rest.chars().next() {
        let is_id = rest.get(..24).is_some_and(|id| {
            id != "5f0000000000000000000001"
                && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        });
        let length = if is_id {
            result.push_str("OID");
            24
        } else {
            result.push(first);
            first.len_utf8()
        };
        rest = &rest[length..];
    }
    result
}

fn extended_json(value: &Value) -> String {
    Document::from_php(value)
        .unwrap()
        .to_canonical_extended_json()
}

fn undated(file: &Value) -> PhpArray {
    let mut file = to_array(file);
    let date = Key::from("uploadDate");
    if file.get(&date).is_some_and(|date| !date.is_null()) {
        file.insert(date, Value::from("set"));
    }
    file
}

fn bytes(bytes: Option<impl Into<Value>>) -> Value {
    bytes.map_or(Value::Bool(false), Into::into)
}

/// `Some`, or PHP's `false`.
fn or_false(value: Option<impl Into<Value>>) -> Value {
    bytes(value)
}

/// An operation on the stream `stream`.
fn on_stream(
    bucket: &Bucket,
    name: &str,
    stream: &Resource,
    arguments: &[Value],
) -> Result<Value, Thrown> {
    let value = Value::Resource(stream.clone());
    Ok(match name {
        "read" => bytes(fread(stream, int(&arguments[0]))?),
        "write" => or_false(fwrite(stream, text(&arguments[0]).as_bytes())?),
        "seek" => Value::Int(fseek(stream, int(&arguments[0]), int(&arguments[1]))?),
        "tell" => or_false(ftell(stream)?),
        "eof" => Value::Bool(feof(stream)?),
        "stat" => match fstat(stream)? {
            None => Value::Bool(false),
            Some(mut stat) => {
                for key in [
                    Key::Int(9),
                    Key::Int(10),
                    Key::from("mtime"),
                    Key::from("ctime"),
                ] {
                    let is_set = matches!(stat.get(&key), Some(Value::Int(1..)));
                    stat.insert(key, Value::Bool(is_set));
                }
                Value::Array(stat)
            }
        },
        "close" => Value::Bool(fclose(stream)?),
        "contents" => bytes(stream_get_contents(
            stream,
            (!arguments[0].is_null()).then(|| int(&arguments[0])),
            int(&arguments[1]),
        )?),
        "document" => Value::Array(undated(&bucket.file_document_for_stream(&value)?)),
        "id" => bucket.file_id_for_stream(&value)?,
        other => panic!("{other}"),
    })
}

fn run(
    bucket: &Bucket,
    handles: &mut HashMap<i64, Resource>,
    operation: &[Value],
) -> Result<Value, Thrown> {
    let (name, a) = operation.split_first().unwrap();
    let name = text(name);
    let opened = match name {
        "open_upload" => bucket.open_upload_stream(text(&a[1]), &array(&a[2])),
        "open_download" => bucket.open_download_stream(&argument(&a[1])),
        "open_download_by_name" => {
            bucket.open_download_stream_by_name(text(&a[1]), &revision(&a[2]))
        }
        "fopen" => {
            let options = php_array!["gridfs" => argument(&a[3])];
            let context = stream_context_create(&options)?;
            let path = text(&a[1]).as_bytes();
            let mode = text(&a[2]).as_bytes();
            match thrown(fopen_with_context(path, mode, Some(&context)))? {
                Some(stream) => Ok(stream),
                None => return Ok(Value::Bool(false)),
            }
        }
        _ => return other(bucket, handles, name, a),
    };
    handles.insert(int(&a[0]), opened?);
    Ok(Value::from("open"))
}

fn revision(revision: &Value) -> PhpArray {
    php_array!["revision" => Value::Int(int(revision))]
}

fn other(
    bucket: &Bucket,
    handles: &mut HashMap<i64, Resource>,
    name: &str,
    a: &[Value],
) -> Result<Value, Thrown> {
    let path = |index: usize| text(&a[index]).as_bytes();
    let done = |()| Value::Null;
    Ok(match name {
        "corrupt" => corrupt(bucket, &list(&a[0]))?,
        "upload" => {
            let source = create_stream(text(&a[1]));
            bucket.upload_from_stream(text(&a[0]), &source, &array(&a[2]))?
        }
        "download" | "download_by_name" => {
            let destination = create_stream("");
            if name == "download" {
                bucket.download_to_stream(&argument(&a[0]), &destination)?;
            } else {
                bucket.download_to_stream_by_name(text(&a[0]), &destination, &revision(&a[1]))?;
            }
            bytes(stream_get_contents(resource(&destination), None, 0)?)
        }
        "delete" => bucket.delete(&argument(&a[0])).map(done)?,
        "delete_by_name" => bucket.delete_by_name(text(&a[0])).map(done)?,
        "rename" => bucket.rename(&argument(&a[0]), text(&a[1])).map(done)?,
        "rename_by_name" => bucket.rename_by_name(text(&a[0]), text(&a[1])).map(done)?,
        "put" => or_false(thrown(file_put_contents(path(0), path(1), 0, None))?),
        "get" => bytes(thrown(file_get_contents(path(0), None, 0, None))?),
        "file_rename" => Value::Bool(thrown(rename(path(0), path(1), None))?),
        "unlink" => Value::Bool(thrown(unlink(path(0), None))?),
        "copy" => Value::Bool(thrown(copy(path(0), path(1), None))?),
        "file_exists" => Value::Bool(thrown(file_exists(path(0)))?),
        "is_file" => Value::Bool(thrown(is_file(path(0)))?),
        "is_dir" => Value::Bool(thrown(is_dir(path(0)))?),
        "filesize" => or_false(thrown(filesize(path(0)))?),
        "filetype" => or_false(thrown(filetype(path(0)))?),
        _ => {
            let handle = int(&a[0]);
            let stream = if name == "close" {
                handles.remove(&handle).unwrap()
            } else {
                handles[&handle].clone()
            };
            on_stream(bucket, name, &stream, &a[1..])?
        }
    })
}

/// Changes documents behind the bucket's back: how many.
fn corrupt(bucket: &Bucket, a: &[Value]) -> Result<Value, Thrown> {
    let collection = if text(&a[0]) == "files" {
        bucket.files_collection()
    } else {
        bucket.chunks_collection()
    };
    let filter = argument(&a[1]);
    let none = PhpArray::new();
    let count = if a[2].is_null() {
        collection.delete_many(&filter, &none)?.deleted_count()?
    } else {
        let update = Value::Array(php_array!["$set" => argument(&a[2])]);
        let result = collection.update_one(&filter, &update, &none)?;
        result.matched_count()?
    };
    Ok(Value::Int(count))
}

fn thrown_json(thrown: &Thrown, database: &str) -> Value {
    let message = stable(&thrown.message.to_string_lossy(), database);
    let mut result = vec![Value::from(&*thrown.class), Value::from(message)];
    if let Some(previous) = &thrown.previous {
        result.push(thrown_json(previous, database));
    }
    Value::Array(PhpArray::list(result))
}

/// The documents at the end, without what each run has of its own.
fn contents(bucket: &Bucket) -> Vec<String> {
    let mut contents = Vec::new();
    for (collection, sort) in [
        (bucket.files_collection(), "{'filename': 1, '_id': 1}"),
        (bucket.chunks_collection(), "{'n': 1, 'data': 1}"),
    ] {
        let options = php_array!["typeMap" => arrays(), "sort" => ja(sort)];
        let documents = collection.find(&j("[]"), &options).unwrap();
        for document in documents.to_array().unwrap() {
            let mut document = undated(&document);
            document.remove(&Key::from("_id"));
            document.remove(&Key::from("files_id"));
            contents.push(extended_json(&Value::Array(document)));
        }
    }
    contents
}

/// `GRIDFS_VECTORS` names another file of the recorder.
#[test]
fn recorded_operations() {
    let Some(grid_fs) = grid_fs("recorded_operations") else {
        return;
    };
    let database = &grid_fs.fixture.database;
    let vectors = env::var("GRIDFS_VECTORS").map_or_else(
        |_| include_str!("../data/gridfs.json").to_owned(),
        |file| fs::read_to_string(file).unwrap(),
    );
    let cases = list(&json::decode_assoc(vectors.as_bytes(), 512, false).unwrap());
    let mut report = String::new();
    let mut failures = 0;
    let mut check = |index: usize, what: &Value, expected: &[Value], actual: &[Value]| {
        if !expected.iter().zip(actual).all(|(a, b)| same(a, b)) {
            failures += 1;
            let [what, expected, actual] = [slice::from_ref(what), expected, actual]
                .map(|values| json_encode(&Value::Array(PhpArray::list(values.iter().cloned()))));
            writeln!(
                report,
                "case {index}, {what}:\n  PHP:  {expected}\n  Rust: {actual}"
            )
            .unwrap();
        }
    };
    for (index, case) in cases.iter().enumerate() {
        let bucket = grid_fs.bucket(&array(&at(case, "options"))).unwrap();
        bucket.drop().unwrap();
        bucket
            .register_global_stream_wrapper_alias("alias")
            .unwrap();
        let mut handles = HashMap::new();
        for step in array_values(&at(case, "steps")) {
            let [operation, result, errors] = list(&step).try_into().unwrap();
            // Two files must not have the same upload date.
            sleep(Duration::from_micros(1500));
            let (actual, raised) = collect(|| run(&bucket, &mut handles, &list(&operation)));
            let actual = match actual {
                Ok(value) => {
                    let value = Value::Array(php_array!["v" => value]);
                    Value::from(stable(&extended_json(&value), database))
                }
                Err(thrown) => thrown_json(&thrown, database),
            };
            let raised = raised
                .iter()
                .map(|error| Value::from(stable(&error.message.to_string_lossy(), database)));
            let raised = Value::Array(PhpArray::list(raised));
            check(index, &operation, &[result, errors], &[actual, raised]);
        }
        let actual = contents(&bucket).into_iter().map(Value::from);
        let actual = Value::Array(PhpArray::list(actual));
        let expected = at(case, "contents");
        check(index, &Value::from("contents"), &[expected], &[actual]);
    }
    assert_eq!(0, failures, "\n{report}");
}
