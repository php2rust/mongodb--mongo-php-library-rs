//! Upstream: mongodb/mongodb tests/Builder/Update/AddToSetOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::assert_same_update;

#[test]
fn testAddToArray() -> Result<(), Thrown> {
    let update = update::add_to_set(php_array!["tags" => "accessories"])?;
    assert_same_update("update", "AddToSetAddToArray", &update)
}

#[test]
fn testUseEachModifier() -> Result<(), Thrown> {
    let update = update::add_to_set(php_array![
        "tags" => php_array![
            "$each" => php_array!["camera", "electronics", "accessories"],
        ],
    ])?;
    assert_same_update("update", "AddToSetUseEachModifier", &update)
}

#[test]
fn testValueAlreadyExists() -> Result<(), Thrown> {
    let update = update::add_to_set(php_array!["tags" => "camera"])?;
    assert_same_update("update", "AddToSetValueAlreadyExists", &update)
}
