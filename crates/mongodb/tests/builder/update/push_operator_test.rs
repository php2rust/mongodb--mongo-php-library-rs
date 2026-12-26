//! Upstream: mongodb/mongodb tests/Builder/Update/PushOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::{assert_same_update, object};

#[test]
fn testAppendAValueToAnArray() -> Result<(), Thrown> {
    let update = update::push(php_array!["scores" => 89])?;
    assert_same_update("update", "PushAppendAValueToAnArray", &update)
}

#[test]
fn testAppendAValueToArraysInMultipleDocuments() -> Result<(), Thrown> {
    let update = update::push(php_array!["scores" => 95])?;
    assert_same_update(
        "update",
        "PushAppendAValueToArraysInMultipleDocuments",
        &update,
    )
}

#[test]
fn testAppendMultipleValuesToAnArray() -> Result<(), Thrown> {
    let update =
        update::push(php_array!["scores" => php_array!["$each" => php_array![90, 92, 85]]])?;
    assert_same_update("update", "PushAppendMultipleValuesToAnArray", &update)
}

#[test]
fn testUsePushWithMultipleModifiers() -> Result<(), Thrown> {
    let update = update::push(php_array![
        "quizzes" => php_array![
            "$each" => php_array![
                object(php_array!["wk" => 5, "score" => 8]),
                object(php_array!["wk" => 6, "score" => 7]),
                object(php_array!["wk" => 7, "score" => 6]),
            ],
            "$sort" => object(php_array!["score" => -1]),
            "$slice" => 3,
        ],
    ])?;
    assert_same_update("update", "PushUsePushWithMultipleModifiers", &update)
}
