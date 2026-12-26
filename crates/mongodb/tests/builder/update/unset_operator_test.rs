//! Upstream: mongodb/mongodb tests/Builder/Update/UnsetOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{expression, update};

use crate::builder::support::assert_same_update;

#[test]
fn testRemoveFields() -> Result<(), Thrown> {
    let update = update::unset(php_array![
        "quantity",
        expression::string_field_path("instock")?
    ])?;
    assert_same_update("update", "UnsetRemoveFields", &update)
}
