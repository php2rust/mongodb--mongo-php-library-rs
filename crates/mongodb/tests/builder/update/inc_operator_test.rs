//! Upstream: mongodb/mongodb tests/Builder/Update/IncOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::assert_same_update;

#[test]
fn testIncrementFields() -> Result<(), Thrown> {
    let update = update::inc(php_array!["quantity" => -2, "metrics.orders" => 1])?;
    assert_same_update("update", "IncIncrementFields", &update)
}
