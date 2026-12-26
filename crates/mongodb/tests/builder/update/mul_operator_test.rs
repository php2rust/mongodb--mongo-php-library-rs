//! Upstream: mongodb/mongodb tests/Builder/Update/MulOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::{assert_same_update, decimal128};

#[test]
fn testMultiplyTheValueOfAField() -> Result<(), Thrown> {
    let update = update::mul(php_array!["price" => decimal128("1.25"), "quantity" => 2])?;
    assert_same_update("update", "MulMultiplyTheValueOfAField", &update)
}
