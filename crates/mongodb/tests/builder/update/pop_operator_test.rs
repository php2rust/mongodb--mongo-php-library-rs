//! Upstream: mongodb/mongodb tests/Builder/Update/PopOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::assert_same_update;

#[test]
fn testRemoveTheFirstItemOfAnArray() -> Result<(), Thrown> {
    let update = update::pop(php_array!["scores" => -1])?;
    assert_same_update("update", "PopRemoveTheFirstItemOfAnArray", &update)
}

#[test]
fn testRemoveTheLastItemOfAnArray() -> Result<(), Thrown> {
    let update = update::pop(php_array!["scores" => 1])?;
    assert_same_update("update", "PopRemoveTheLastItemOfAnArray", &update)
}
