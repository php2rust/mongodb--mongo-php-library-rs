//! Upstream: mongodb/mongodb tests/Builder/Update/SetOnInsertOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Update, update};

use crate::builder::support::assert_same_update;

#[test]
fn testUpsertWithSetOnInsert() -> Result<(), Thrown> {
    let update = Update::new(php_array![
        update::set(php_array!["item" => "apple"])?,
        update::set_on_insert(php_array!["defaultQty" => 100])?,
    ])?;
    assert_same_update("update", "SetOnInsertUpsertWithSetOnInsert", &update)
}
