//! Upstream: mongodb/mongodb tests/Operation/FindAndModifyTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::operation::FindAndModify;

use crate::support::*;

fn collection() -> String {
    collection_name("FindAndModifyTest")
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("arrayFilters", invalid_array_values(false)),
            ("bypassDocumentValidation", invalid_boolean_values(false)),
            ("codec", invalid_document_codec_values()),
            ("collation", invalid_document_values(false)),
            ("fields", invalid_document_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("new", invalid_boolean_values(false)),
            ("query", invalid_document_values(false)),
            ("remove", invalid_boolean_values(false)),
            ("session", invalid_session_values(false)),
            ("sort", invalid_document_values(false)),
            ("typeMap", invalid_array_values(false)),
            ("update", invalid_update_values()),
            ("upsert", invalid_boolean_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| FindAndModify::new(&database_name(), &collection(), options),
    );
}

#[test]
fn testConstructorUpdateAndRemoveOptionsAreMutuallyExclusive() {
    expect_exception_message(
        FindAndModify::new(
            &database_name(),
            &collection(),
            &php_array!["remove" => true, "update" => PhpArray::new()],
        ),
        INVALID_ARGUMENT,
        "The \"remove\" option must be true or an \"update\" document must be specified, but not both",
    );
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "arrayFilters" => PhpArray::list([Value::Array(php_array!["x" => 1_i64])]),
        "bypassDocumentValidation" => true,
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "fields" => php_array!["_id" => 0_i64],
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "new" => true,
        "query" => php_array!["y" => 2_i64],
        "sort" => php_array!["x" => 1_i64],
        "update" => php_array!["$set" => php_array!["x" => 2_i64]],
        "upsert" => true,
        "let" => php_array!["a" => 3_i64],
        "remove" => false,
        "typeMap" => php_array!["root" => "array"],
        "writeConcern" => WriteConcern::new(&Value::Int(0), None, None).unwrap().object(),
    ];
    let operation = FindAndModify::new(&database_name(), &collection(), &options).unwrap();
    let expected = php_array![
        "findAndModify" => collection(),
        "new" => true,
        "upsert" => true,
        "collation" => obj(php_array!["locale" => "fr"]),
        "fields" => obj(php_array!["_id" => 0_i64]),
        "let" => obj(php_array!["a" => 3_i64]),
        "query" => obj(php_array!["y" => 2_i64]),
        "sort" => obj(php_array!["x" => 1_i64]),
        "update" => obj(php_array!["$set" => php_array!["x" => 2_i64]]),
        "arrayFilters" => PhpArray::list([Value::Array(php_array!["x" => 1_i64])]),
        "bypassDocumentValidation" => true,
        "comment" => "explain me",
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
    ];
    assert_command(expected, operation.command_document().unwrap());
}
