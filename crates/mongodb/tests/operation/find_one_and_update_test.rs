//! Upstream: mongodb/mongodb tests/Operation/FindOneAndUpdateTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::operation::FindOneAndUpdate;

use crate::support::*;

fn collection() -> String {
    collection_name("FindOneAndUpdateTest")
}

fn empty() -> Value {
    Value::Array(PhpArray::new())
}

fn update(update: &Value, options: &PhpArray) -> Result<FindOneAndUpdate, Thrown> {
    FindOneAndUpdate::new(&database_name(), &collection(), &empty(), update, options)
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        FindOneAndUpdate::new(
            &database_name(),
            &collection(),
            filter,
            &empty(),
            &PhpArray::new(),
        )
    });
}

#[test]
fn testConstructorUpdateArgumentTypeCheck() {
    document_argument_checks(|value| update(value, &PhpArray::new()));
}

#[test]
fn testConstructorUpdateArgumentProhibitsReplacementDocumentOrEmptyPipeline() {
    let mut values = replacement_documents();
    values.extend(empty_update_pipelines());
    for value in values {
        expect_exception_message(
            update(&value, &PhpArray::new()),
            INVALID_ARGUMENT,
            "Expected update operator(s) or non-empty pipeline for $update",
        );
    }
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("projection", invalid_document_values(false)),
            ("returnDocument", invalid_integer_values(false)),
        ],
        |options| update(&Value::Array(set_x()), options),
    );
}

#[test]
fn testConstructorReturnDocumentOption() {
    for return_document in [-1_i64, 0, 3] {
        expect_exception(
            update(&empty(), &php_array!["returnDocument" => return_document]),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "arrayFilters" => PhpArray::list([Value::Array(php_array!["x" => 1_i64])]),
        "bypassDocumentValidation" => true,
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "sort" => php_array!["x" => 1_i64],
        "upsert" => true,
        "let" => php_array!["a" => 3_i64],
        "projection" => php_array!["_id" => 0_i64],
        "returnDocument" => FindOneAndUpdate::RETURN_DOCUMENT_AFTER,
        "typeMap" => php_array!["root" => "array"],
        "writeConcern" => WriteConcern::new(&Value::from("majority"), None, None).unwrap().object(),
    ];
    let operation = FindOneAndUpdate::new(
        &database_name(),
        &collection(),
        &Value::Array(php_array!["y" => 2_i64]),
        &Value::Array(php_array!["$set" => php_array!["x" => 2_i64]]),
        &options,
    )
    .unwrap();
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
