//! Upstream: mongodb/mongodb tests/Operation/CreateIndexesTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::operation::CreateIndexes;

use crate::support::*;

fn collection() -> String {
    collection_name("CreateIndexesTest")
}

fn create(indexes: &PhpArray) -> Result<CreateIndexes, Thrown> {
    CreateIndexes::new(&database_name(), &collection(), indexes, &PhpArray::new())
}

fn key_x() -> PhpArray {
    php_array!["key" => php_array!["x" => 1_i64]]
}

#[test]
fn testConstructorIndexesArgumentMustBeAList() {
    expect_exception_message(
        create(&php_array![1_i64 => key_x()]),
        INVALID_ARGUMENT,
        "$indexes is not a list",
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            (
                "commitQuorum",
                vec![
                    Value::Float(3.14),
                    Value::Bool(true),
                    Value::Array(PhpArray::new()),
                    std_class(),
                ],
            ),
            ("maxTimeMS", invalid_integer_values(false)),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| {
            CreateIndexes::new(
                &database_name(),
                &collection(),
                &PhpArray::list([Value::Array(key_x())]),
                options,
            )
        },
    );
}

#[test]
fn testConstructorRequiresAtLeastOneIndex() {
    expect_exception_message(
        create(&PhpArray::new()),
        INVALID_ARGUMENT,
        "$indexes is empty",
    );
}

#[test]
fn testConstructorRequiresIndexSpecificationsToBeAnArray() {
    for index in invalid_array_values(false) {
        expect_exception_message(
            create(&PhpArray::list([index])),
            INVALID_ARGUMENT,
            "Expected $index[0] to have type \"array\"",
        );
    }
}

#[test]
fn testConstructorRequiresIndexSpecificationKey() {
    expect_exception_message(
        create(&PhpArray::list([Value::Array(PhpArray::new())])),
        INVALID_ARGUMENT,
        "Required \"key\" document is missing from index specification",
    );
}

#[test]
fn testConstructorRequiresIndexSpecificationKeyToBeADocument() {
    for key in invalid_document_values(false) {
        expect_exception_message(
            create(&PhpArray::list([Value::Array(php_array!["key" => key])])),
            INVALID_ARGUMENT,
            "Expected \"key\" option to have type \"document\" (array or object)",
        );
    }
}

#[test]
fn testConstructorValidatesIndexSpecificationKeyOrder() {
    let orders = [
        Value::Bool(true),
        Value::Array(PhpArray::new()),
        std_class(),
        Value::Null,
    ];
    for order in orders {
        let key = || php_array!["x" => order.clone()];
        for key in [
            Value::Array(key()),
            object(key()),
            bson_document(key()),
            document(key()),
        ] {
            expect_exception_message(
                create(&PhpArray::list([Value::Array(php_array!["key" => key])])),
                INVALID_ARGUMENT,
                "Expected order value for \"x\" field within \"key\" option to have type \"numeric or string\"",
            );
        }
    }
}

#[test]
fn testConstructorRequiresIndexSpecificationNameToBeString() {
    for name in invalid_string_values(false) {
        expect_exception_message(
            create(&PhpArray::list([Value::Array(
                php_array!["key" => php_array!["x" => 1_i64], "name" => name],
            )])),
            INVALID_ARGUMENT,
            "Expected \"name\" option to have type \"string\"",
        );
    }
}
