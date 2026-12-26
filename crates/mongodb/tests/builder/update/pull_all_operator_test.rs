//! Upstream: mongodb/mongodb tests/Builder/Update/PullAllOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::assert_same_update;

#[test]
fn testRemoveMultipleValuesFromAnArray() -> Result<(), Thrown> {
    let update = update::pull_all(php_array!["scores" => php_array![0, 5]])?;
    assert_same_update("update", "PullAllRemoveMultipleValuesFromAnArray", &update)
}
