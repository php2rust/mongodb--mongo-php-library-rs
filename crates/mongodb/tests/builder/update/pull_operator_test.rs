//! Upstream: mongodb/mongodb tests/Builder/Update/PullOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{query, update};

use crate::builder::support::{assert_same_update, object};

#[test]
fn testRemoveAllItemsThatEqualASpecifiedValue() -> Result<(), Thrown> {
    let update = update::pull(php_array![
        "fruits" => query::r#in(php_array!["apples", "oranges"])?,
        "vegetables" => "carrots",
    ])?;
    assert_same_update(
        "update",
        "PullRemoveAllItemsThatEqualASpecifiedValue",
        &update,
    )
}

#[test]
fn testRemoveAllItemsThatMatchASpecifiedPullCondition() -> Result<(), Thrown> {
    let update = update::pull(php_array!["votes" => query::gte(6)?])?;
    assert_same_update(
        "update",
        "PullRemoveAllItemsThatMatchASpecifiedPullCondition",
        &update,
    )
}

#[test]
fn testRemoveDocumentsFromNestedArrays() -> Result<(), Thrown> {
    let update = update::pull(php_array![
        "results" => object(php_array![
            "answers" => query::elem_match(object(php_array!["q" => 2, "a" => query::gte(8)?]))?,
        ]),
    ])?;
    assert_same_update("update", "PullRemoveDocumentsFromNestedArrays", &update)
}

#[test]
fn testRemoveItemsFromAnArrayOfDocuments() -> Result<(), Thrown> {
    let update =
        update::pull(php_array!["results" => object(php_array!["score" => 8, "item" => "B"])])?;
    assert_same_update("update", "PullRemoveItemsFromAnArrayOfDocuments", &update)
}
