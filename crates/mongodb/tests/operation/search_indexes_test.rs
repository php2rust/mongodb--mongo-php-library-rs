//! Upstream: mongodb/mongodb tests/Operation/CreateSearchIndexesTest.php tests/Operation/DropSearchIndexTest.php tests/Operation/ListSearchIndexesTest.php tests/Operation/UpdateSearchIndexTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::operation::{
    CreateSearchIndexes, DropSearchIndex, ListSearchIndexes, UpdateSearchIndex,
};

use crate::support::*;

const DEFINITION: &str = "{'mappings': {'dynamic': true}}";

fn create(indexes: &PhpArray) -> Result<CreateSearchIndexes, Thrown> {
    CreateSearchIndexes::new("db", "coll", indexes, &PhpArray::new())
}

fn create_one(index: PhpArray) -> Result<CreateSearchIndexes, Thrown> {
    create(&PhpArray::list([Value::Array(index)]))
}

#[test]
fn testConstructorIndexesArgumentMustBeAList() {
    expect_exception_message(
        create(&ja(
            "{'1': {'name': 'index name', 'definition': {'mappings': {'dynamic': true}}}}",
        )),
        INVALID_ARGUMENT,
        "$indexes is not a list",
    );
}

#[test]
fn testCreateConstructorIndexDefinitionMustBeADocument() {
    for index in invalid_array_values(false) {
        expect_exception_message(
            create(&PhpArray::list([index])),
            INVALID_ARGUMENT,
            "Expected $indexes[0] to have type \"array\"",
        );
    }
}

#[test]
fn testConstructorIndexNameMustBeAString() {
    for name in invalid_string_values(false) {
        expect_exception_message(
            create_one(php_array!["name" => name, "definition" => j(DEFINITION)]),
            INVALID_ARGUMENT,
            "Expected \"name\" option to have type \"string\"",
        );
    }
}

#[test]
fn testConstructorIndexTypeMustBeAString() {
    for index_type in invalid_string_values(false) {
        expect_exception_message(
            create_one(php_array!["type" => index_type, "definition" => j(DEFINITION)]),
            INVALID_ARGUMENT,
            "Expected \"type\" option to have type \"string\"",
        );
    }
}

#[test]
fn testConstructorIndexDefinitionMustBeDefined() {
    expect_exception_message(
        create_one(php_array!["name" => "index name"]),
        INVALID_ARGUMENT,
        "Required \"definition\" document is missing from search index specification",
    );
}

#[test]
fn testConstructorIndexDefinitionMustBeAnArray() {
    for definition in invalid_document_values(false) {
        expect_exception_message(
            create_one(php_array!["definition" => definition]),
            INVALID_ARGUMENT,
            "Expected \"definition\" option to have type \"document\"",
        );
    }
}

#[test]
fn testDropConstructorIndexNameMustNotBeEmpty() {
    expect_exception(
        DropSearchIndex::new("db", "coll", "", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
}

#[test]
fn testListConstructorIndexNameMustNotBeEmpty() {
    expect_exception(
        ListSearchIndexes::new("db", "coll", &php_array!["name" => ""]),
        INVALID_ARGUMENT,
    );
}

#[test]
fn testListConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("batchSize", invalid_integer_values(false)),
            ("codec", vec![Value::from("foo")]),
        ],
        |options| ListSearchIndexes::new("db", "coll", options),
    );
}

#[test]
fn testUpdateConstructorIndexNameMustNotBeEmpty() {
    expect_exception(
        UpdateSearchIndex::new("db", "coll", "", &j("[]"), &PhpArray::new()),
        INVALID_ARGUMENT,
    );
}

#[test]
fn testUpdateConstructorIndexDefinitionMustBeADocument() {
    document_argument_checks(|definition| {
        UpdateSearchIndex::new("db", "coll", "index name", definition, &PhpArray::new())
    });
}
