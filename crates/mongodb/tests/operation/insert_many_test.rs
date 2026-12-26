//! Upstream: mongodb/mongodb tests/Operation/InsertManyTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::InsertMany;

use crate::support::*;

fn collection() -> String {
    collection_name("InsertManyTest")
}

fn one_document() -> PhpArray {
    PhpArray::list([Value::Array(php_array!["x" => 1_i64])])
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    for (database, collection) in invalid_database_and_collection_names() {
        expect_exception(
            InsertMany::new(database, collection, &one_document(), &PhpArray::new()),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testConstructorDocumentsMustNotBeEmpty() {
    expect_exception_message(
        InsertMany::new(
            &database_name(),
            &collection(),
            &PhpArray::new(),
            &PhpArray::new(),
        ),
        INVALID_ARGUMENT,
        "$documents is empty",
    );
}

#[test]
fn testConstructorDocumentsMustBeAList() {
    expect_exception_message(
        InsertMany::new(
            &database_name(),
            &collection(),
            &php_array![1_i64 => php_array!["x" => 1_i64]],
            &PhpArray::new(),
        ),
        INVALID_ARGUMENT,
        "$documents is not a list",
    );
}

#[test]
fn testConstructorDocumentsArgumentElementTypeChecks() {
    for document in invalid_document_values(false) {
        let thrown = expect_exception(
            InsertMany::new(
                &database_name(),
                &collection(),
                &PhpArray::list([document]),
                &PhpArray::new(),
            ),
            INVALID_ARGUMENT,
        );
        let message = thrown.message.to_string_lossy();
        assert!(
            message.starts_with("Expected $documents[0] to have type \""),
            "{message}"
        );
    }
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("bypassDocumentValidation", invalid_boolean_values(false)),
            ("codec", invalid_document_codec_values()),
            ("ordered", invalid_boolean_values(true)),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| InsertMany::new(&database_name(), &collection(), &one_document(), options),
    );
}

#[test]
fn testCodecRejectsInvalidDocuments() {
    rejects_unencodable_values(|options| InsertMany::new("db", "coll", &ja("[{'x': 1}]"), options));
}
