//! Upstream: mongodb/mongodb tests/Builder/Update/BitOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::assert_same_update;

#[test]
fn testBitwiseAND() -> Result<(), Thrown> {
    let update = update::bit(php_array!["expdata" => php_array!["and" => 10]])?;
    assert_same_update("update", "BitBitwiseAND", &update)
}

#[test]
fn testBitwiseOR() -> Result<(), Thrown> {
    let update = update::bit(php_array!["expdata" => php_array!["or" => 5]])?;
    assert_same_update("update", "BitBitwiseOR", &update)
}

#[test]
fn testBitwiseXOR() -> Result<(), Thrown> {
    let update = update::bit(php_array!["expdata" => php_array!["xor" => 5]])?;
    assert_same_update("update", "BitBitwiseXOR", &update)
}
