//! Upstream: mongodb/mongodb tests/Operation/UpdateOneTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::operation::UpdateOne;

use crate::support::*;

fn update(update: &Value) -> Result<UpdateOne, Thrown> {
    UpdateOne::new(
        &database_name(),
        &collection_name("UpdateOneTest"),
        &Value::Array(php_array!["x" => 1_i64]),
        update,
        &PhpArray::new(),
    )
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        UpdateOne::new(
            &database_name(),
            &collection_name("UpdateOneTest"),
            filter,
            &Value::Array(set_x()),
            &PhpArray::new(),
        )
    });
}

#[test]
fn testConstructorUpdateArgumentTypeCheck() {
    document_argument_checks(update);
}

#[test]
fn testConstructorUpdateArgument() {
    let mut values = update_documents();
    values.extend(update_pipelines());
    for value in values {
        update(&value).unwrap();
    }
}

#[test]
fn testConstructorUpdateArgumentProhibitsReplacementDocumentOrEmptyPipeline() {
    let mut values = replacement_documents();
    values.extend(empty_update_pipelines());
    for value in values {
        expect_exception_message(
            update(&value),
            INVALID_ARGUMENT,
            "Expected update operator(s) or non-empty pipeline for $update",
        );
    }
}
