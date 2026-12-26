//! Upstream: mongodb/mongodb tests/Operation/InsertOneTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::InsertOne;

use crate::support::*;

fn collection() -> String {
    collection_name("InsertOneTest")
}

fn x1() -> Value {
    Value::Array(php_array!["x" => 1_i64])
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    for (database, collection) in invalid_database_and_collection_names() {
        expect_exception(
            InsertOne::new(database, collection, &x1(), &PhpArray::new()),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testConstructorDocumentArgumentTypeCheck() {
    document_argument_checks(|document| {
        InsertOne::new(&database_name(), &collection(), document, &PhpArray::new())
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("bypassDocumentValidation", invalid_boolean_values(false)),
            ("codec", invalid_document_codec_values()),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| InsertOne::new(&database_name(), &collection(), &x1(), options),
    );
}

#[test]
fn testCodecRejectsInvalidDocuments() {
    rejects_unencodable_values(|options| InsertOne::new("db", "coll", &j("{'x': 1}"), options));
}
