//! Upstream: mongodb/mongodb tests/Operation/DeleteTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::operation::Delete;

use crate::support::*;

fn collection() -> String {
    collection_name("DeleteTest")
}

fn x1() -> Value {
    Value::Array(php_array!["x" => 1_i64])
}

fn empty() -> Value {
    Value::Array(PhpArray::new())
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    for (database, collection) in invalid_database_and_collection_names() {
        expect_exception(
            Delete::new(database, collection, &x1(), 1, &PhpArray::new()),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        Delete::new(&database_name(), &collection(), filter, 0, &PhpArray::new())
    });
}

#[test]
fn testConstructorLimitArgumentMustBeOneOrZero() {
    for limit in [-1, 2] {
        expect_exception_message(
            Delete::new(
                &database_name(),
                &collection(),
                &empty(),
                limit,
                &PhpArray::new(),
            ),
            INVALID_ARGUMENT,
            "$limit must be 0 or 1",
        );
    }
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("collation", invalid_document_values(false)),
            ("hint", invalid_hint_values()),
            ("let", invalid_document_values(false)),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| Delete::new(&database_name(), &collection(), &empty(), 1, options),
    );
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "collation" => php_array!["locale" => "fr"],
        "hint" => "_id_",
        "let" => php_array!["a" => 1_i64],
        "comment" => "explain me",
        "writeConcern" => WriteConcern::new(&Value::Int(0), None, None).unwrap().object(),
    ];
    let operation = Delete::new(&database_name(), &collection(), &x1(), 0, &options).unwrap();
    let expected = php_array![
        "delete" => collection(),
        "deletes" => PhpArray::list([Value::Array(php_array![
            "q" => obj(php_array!["x" => 1_i64]),
            "limit" => 0_i64,
            "collation" => obj(php_array!["locale" => "fr"]),
            "hint" => "_id_",
        ])]),
        "comment" => "explain me",
        "let" => obj(php_array!["a" => 1_i64]),
    ];
    assert_command(expected, operation.command_document());
}

#[test]
fn testExplainableCommandDocumentWithEmptyFilter() {
    let operation = Delete::new(
        &database_name(),
        &collection(),
        &empty(),
        1,
        &PhpArray::new(),
    )
    .unwrap();
    let expected = php_array![
        "delete" => collection(),
        "deletes" => PhpArray::list([Value::Array(php_array![
            "q" => obj(PhpArray::new()),
            "limit" => 1_i64,
        ])]),
    ];
    assert_command(expected, operation.command_document());
}
