//! Upstream: mongodb/mongodb tests/Operation/FindTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference};
use php2rs_mongodb_mongodb::operation::Find;

use crate::support::*;

fn collection() -> String {
    collection_name("FindTest")
}

fn empty() -> Value {
    Value::Array(PhpArray::new())
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    for (database, collection) in invalid_database_and_collection_names() {
        expect_exception(
            Find::new(
                database,
                collection,
                &Value::Array(php_array!["x" => 1_i64]),
                &PhpArray::new(),
            ),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        Find::new(&database_name(), &collection(), filter, &PhpArray::new())
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("allowPartialResults", invalid_boolean_values(false)),
            ("batchSize", invalid_integer_values(false)),
            ("codec", invalid_document_codec_values()),
            ("collation", invalid_document_values(false)),
            ("cursorType", invalid_integer_values(false)),
            ("hint", invalid_hint_values()),
            ("limit", invalid_integer_values(false)),
            ("max", invalid_document_values(false)),
            ("maxAwaitTimeMS", invalid_integer_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("min", invalid_document_values(false)),
            ("projection", invalid_document_values(false)),
            ("readConcern", invalid_read_concern_values(false)),
            ("readPreference", invalid_read_preference_values(false)),
            ("returnKey", invalid_boolean_values(false)),
            ("session", invalid_session_values(false)),
            ("showRecordId", invalid_boolean_values(false)),
            ("skip", invalid_integer_values(false)),
            ("sort", invalid_document_values(false)),
            ("typeMap", invalid_array_values(false)),
        ],
        |options| Find::new(&database_name(), &collection(), &empty(), options),
    );
}

#[test]
fn testConstructorCursorTypeOption() {
    for cursor_type in [-1_i64, 0, 4] {
        expect_exception(
            Find::new(
                &database_name(),
                &collection(),
                &empty(),
                &php_array!["cursorType" => cursor_type],
            ),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "allowDiskUse" => true,
        "allowPartialResults" => true,
        "batchSize" => 123_i64,
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "hint" => "_id_",
        "limit" => 15_i64,
        "max" => php_array!["x" => 100_i64],
        "maxTimeMS" => 100_i64,
        "min" => php_array!["x" => 10_i64],
        "noCursorTimeout" => true,
        "projection" => php_array!["_id" => 0_i64],
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "returnKey" => true,
        "showRecordId" => true,
        "skip" => 5_i64,
        "sort" => php_array!["x" => 1_i64],
        "let" => php_array!["y" => 2_i64],
        "cursorType" => Find::NON_TAILABLE,
        "maxAwaitTimeMS" => 500_i64,
        "readPreference" => ReadPreference::new(ReadPreference::SECONDARY_PREFERRED).unwrap().object(),
        "typeMap" => php_array!["root" => "array"],
    ];
    let operation = Find::new(
        &database_name(),
        &collection(),
        &Value::Array(php_array!["x" => 1_i64]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "find" => collection(),
        "filter" => obj(php_array!["x" => 1_i64]),
        "allowDiskUse" => true,
        "allowPartialResults" => true,
        "batchSize" => 123_i64,
        "comment" => "explain me",
        "hint" => "_id_",
        "limit" => 15_i64,
        "maxTimeMS" => 100_i64,
        "noCursorTimeout" => true,
        "projection" => php_array!["_id" => 0_i64],
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "returnKey" => true,
        "showRecordId" => true,
        "skip" => 5_i64,
        "sort" => php_array!["x" => 1_i64],
        "collation" => obj(php_array!["locale" => "fr"]),
        "let" => obj(php_array!["y" => 2_i64]),
        "max" => obj(php_array!["x" => 100_i64]),
        "min" => obj(php_array!["x" => 10_i64]),
    ];
    assert_command(expected, operation.command_document());
}
