//! Upstream: mongodb/mongodb tests/Operation/UpdateTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::operation::Update;

use crate::support::*;

fn collection() -> String {
    collection_name("UpdateTest")
}

fn x1() -> Value {
    Value::Array(php_array!["x" => 1_i64])
}

fn update(filter: &Value, update: &Value, options: &PhpArray) -> Result<Update, Thrown> {
    Update::new(&database_name(), &collection(), filter, update, options)
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    for (database, collection) in invalid_database_and_collection_names() {
        expect_exception(
            Update::new(
                database,
                collection,
                &x1(),
                &Value::Array(set_x()),
                &PhpArray::new(),
            ),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| update(filter, &Value::Array(set_x()), &PhpArray::new()));
}

#[test]
fn testConstructorUpdateArgumentTypeCheck() {
    for value in invalid_update_values() {
        expect_exception(update(&x1(), &value, &PhpArray::new()), TYPE_ERROR);
    }
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("arrayFilters", invalid_array_values(false)),
            ("bypassDocumentValidation", invalid_boolean_values(false)),
            ("collation", invalid_document_values(false)),
            ("hint", invalid_hint_values()),
            ("multi", invalid_boolean_values(false)),
            ("sort", invalid_document_values(false)),
            ("session", invalid_session_values(false)),
            ("upsert", invalid_boolean_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| update(&x1(), &Value::Array(php_array!["y" => 1_i64]), options),
    );
}

#[test]
fn testConstructorMultiOptionProhibitsReplacementDocumentOrEmptyPipeline() {
    let mut values = replacement_documents();
    values.extend(empty_update_pipelines());
    for value in values {
        expect_exception_message(
            update(&x1(), &value, &php_array!["multi" => true]),
            INVALID_ARGUMENT,
            "\"multi\" option cannot be true unless $update has update operator(s) or non-empty pipeline",
        );
    }
}

#[test]
fn testConstructorMultiOptionProhibitsSortOption() {
    expect_exception_message(
        update(
            &x1(),
            &Value::Array(php_array!["$set" => php_array!["x" => 2_i64]]),
            &php_array!["multi" => true, "sort" => php_array!["x" => 1_i64]],
        ),
        INVALID_ARGUMENT,
        "\"sort\" option cannot be used with multi-document updates",
    );
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "arrayFilters" => PhpArray::list([Value::Array(php_array!["x" => 1_i64])]),
        "bypassDocumentValidation" => true,
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "hint" => "_id_",
        "multi" => true,
        "upsert" => true,
        "let" => php_array!["a" => 3_i64],
        "writeConcern" => WriteConcern::new(&Value::from("majority"), None, None).unwrap().object(),
    ];
    let operation = update(
        &x1(),
        &Value::Array(php_array!["$set" => php_array!["x" => 2_i64]]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "update" => collection(),
        "bypassDocumentValidation" => true,
        "updates" => PhpArray::list([Value::Array(php_array![
            "q" => obj(php_array!["x" => 1_i64]),
            "u" => obj(php_array!["$set" => php_array!["x" => 2_i64]]),
            "multi" => true,
            "upsert" => true,
            "arrayFilters" => PhpArray::list([Value::Array(php_array!["x" => 1_i64])]),
            "hint" => "_id_",
            "collation" => obj(php_array!["locale" => "fr"]),
        ])]),
    ];
    assert_command(expected, operation.command_document().unwrap());
}

#[test]
fn testExplainableCommandDocumentWithEmptyFilter() {
    let operation = update(
        &Value::Array(PhpArray::new()),
        &Value::Array(php_array!["$set" => php_array!["x" => 2_i64]]),
        &PhpArray::new(),
    )
    .unwrap();
    let expected = php_array![
        "update" => collection(),
        "updates" => PhpArray::list([Value::Array(php_array![
            "q" => obj(PhpArray::new()),
            "u" => obj(php_array!["$set" => php_array!["x" => 2_i64]]),
            "multi" => false,
            "upsert" => false,
        ])]),
    ];
    assert_command(expected, operation.command_document().unwrap());
}

#[test]
fn testExplainableCommandDocumentWithEmptyReplacement() {
    let operation = update(&x1(), &Value::Array(PhpArray::new()), &PhpArray::new()).unwrap();
    let expected = php_array![
        "update" => collection(),
        "updates" => PhpArray::list([Value::Array(php_array![
            "q" => obj(php_array!["x" => 1_i64]),
            "u" => obj(PhpArray::new()),
            "multi" => false,
            "upsert" => false,
        ])]),
    ];
    assert_command(expected, operation.command_document().unwrap());
}

#[test]
fn testExplainableCommandDocumentWithPipeline() {
    let pipeline =
        || PhpArray::list([Value::Array(php_array!["$set" => php_array!["x" => 2_i64]])]);
    let operation = update(&x1(), &Value::Array(pipeline()), &PhpArray::new()).unwrap();
    let expected = php_array![
        "update" => collection(),
        "updates" => PhpArray::list([Value::Array(php_array![
            "q" => obj(php_array!["x" => 1_i64]),
            "u" => pipeline(),
            "multi" => false,
            "upsert" => false,
        ])]),
    ];
    assert_command(expected, operation.command_document().unwrap());
}
