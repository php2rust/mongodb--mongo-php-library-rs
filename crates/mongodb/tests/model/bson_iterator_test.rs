//! Upstream: mongodb/mongodb tests/Model/BSONIteratorTest.php

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::bson::Document;
use php2rs_mongodb_mongodb::model::BsonIterator;

use crate::support::*;

const UNEXPECTED_VALUE: &str = "MongoDB\\Exception\\UnexpectedValueException";

/// `(string) Document::fromPHP($document)`.
fn bson(document: &str) -> Vec<u8> {
    Document::from_php(&j(document)).unwrap().to_bson().unwrap()
}

/// `provideTypeMapOptionsAndExpectedDocuments()`.
#[test]
fn testValidValues() {
    let data = [
        bson("{'_id': 1, 'x': {'foo': 'bar'}}"),
        bson("{'_id': 3, 'x': {'foo': 'bar'}}"),
    ]
    .concat();
    let bar = || php_array!["foo" => "bar"];
    let documents = |root: fn(PhpArray) -> Value, x: Value| {
        [1_i64, 3].map(|id| root(php_array!["_id" => id, "x" => x.clone()]))
    };
    for (type_map, expected) in [
        (Value::Null, documents(object, object(bar()))),
        (
            j("{'root': 'array', 'document': 'array'}"),
            documents(Value::Array, Value::Array(bar())),
        ),
        (
            j("{'root': 'object', 'document': 'array'}"),
            documents(object, Value::Array(bar())),
        ),
        (
            j("{'root': 'array', 'document': 'stdClass'}"),
            documents(Value::Array, object(bar())),
        ),
    ] {
        let options = php_array!["typeMap" => type_map];
        let mut iterator = BsonIterator::new(data.clone(), &options).unwrap();
        let mut actual = PhpArray::new();
        iterator.rewind().unwrap();
        while iterator.valid().unwrap() {
            let Value::Int(key) = iterator.key().unwrap() else {
                panic!("an integer key")
            };
            actual.insert(key, iterator.current().unwrap());
            iterator.next().unwrap();
        }
        assert_equals(
            &Value::Array(PhpArray::list(expected)),
            &Value::Array(actual),
        );
    }
}

/// An iterator over an empty document, if `after_document`, and the first
/// `length` bytes of another one.
fn truncated(after_document: bool, length: usize) -> BsonIterator {
    let mut data = if after_document {
        bson("[]")
    } else {
        Vec::new()
    };
    data.extend(&bson("[]")[..length]);
    BsonIterator::new(data, &PhpArray::new()).unwrap()
}

#[test]
fn testCannotReadLengthFromFirstDocument() {
    expect_exception_message(
        truncated(false, 3).rewind(),
        UNEXPECTED_VALUE,
        "Expected at least 4 bytes; 3 remaining",
    );
}

#[test]
fn testCannotReadLengthFromSubsequentDocument() {
    let mut iterator = truncated(true, 3);
    iterator.rewind().unwrap();
    expect_exception_message(
        iterator.next(),
        UNEXPECTED_VALUE,
        "Expected at least 4 bytes; 3 remaining",
    );
}

#[test]
fn testCannotReadFirstDocument() {
    expect_exception_message(
        truncated(false, 4).rewind(),
        UNEXPECTED_VALUE,
        "Expected 5 bytes; 4 remaining",
    );
}

#[test]
fn testCannotReadSecondDocument() {
    let mut iterator = truncated(true, 4);
    iterator.rewind().unwrap();
    expect_exception_message(
        iterator.next(),
        UNEXPECTED_VALUE,
        "Expected 5 bytes; 4 remaining",
    );
}
