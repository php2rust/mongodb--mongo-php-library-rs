//! Upstream: mongodb/mongodb tests/Model/IndexInputTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::model::IndexInput;

use crate::support::*;

#[test]
fn testConstructorShouldRequireKey() {
    expect_exception_message(
        IndexInput::new(PhpArray::new()),
        INVALID_ARGUMENT,
        "Required \"key\" document is missing from index specification",
    );
}

#[test]
fn testConstructorShouldRequireKeyToBeArrayOrObject() {
    for key in invalid_document_values(false) {
        expect_exception_message(
            IndexInput::new(php_array!["key" => key]),
            INVALID_ARGUMENT,
            "Expected \"key\" option to have type \"document\"",
        );
    }
}

#[test]
fn testConstructorShouldRequireKeyFieldOrderToBeNumericOrString() {
    for order in [
        Value::Bool(true),
        Value::Array(PhpArray::new()),
        std_class(),
    ] {
        expect_exception_message(
            IndexInput::new(php_array!["key" => php_array!["x" => order]]),
            INVALID_ARGUMENT,
            "Expected order value for \"x\" field within \"key\" option to have type \"numeric or string\"",
        );
    }
}

#[test]
fn testConstructorShouldRequireNameToBeString() {
    for name in invalid_string_values(false) {
        expect_exception_message(
            IndexInput::new(php_array!["key" => php_array!["x" => 1_i64], "name" => name]),
            INVALID_ARGUMENT,
            "Expected \"name\" option to have type \"string\"",
        );
    }
}

#[test]
fn testNameGeneration() {
    let x1 = || php_array!["x" => 1_i64];
    let cases = [
        ("x_1", Value::Array(x1())),
        ("x_1", object(x1())),
        ("x_1", bson_document(x1())),
        ("x_1", document(x1())),
        (
            "x_1_y_-1",
            Value::Array(php_array!["x" => 1_i64, "y" => -1_i64]),
        ),
        (
            "loc_2dsphere",
            Value::Array(php_array!["loc" => "2dsphere"]),
        ),
        (
            "loc_2dsphere_x_1",
            Value::Array(php_array!["loc" => "2dsphere", "x" => 1_i64]),
        ),
        ("doc_text", Value::Array(php_array!["doc" => "text"])),
    ];
    for (expected, key) in cases {
        assert_eq!(
            expected,
            IndexInput::new(php_array!["key" => key]).unwrap().name()
        );
    }
}

#[test]
fn testBsonSerialization() {
    let expected = object(php_array![
        "key" => php_array!["x" => 1_i64],
        "unique" => true,
        "name" => "x_1",
    ]);
    let input =
        IndexInput::new(php_array!["key" => php_array!["x" => 1_i64], "unique" => true]).unwrap();
    assert_equals(&expected, &input.bson_serialize());
}
