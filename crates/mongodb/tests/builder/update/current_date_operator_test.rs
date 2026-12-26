//! Upstream: mongodb/mongodb tests/Builder/Update/CurrentDateOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Update, update};

use crate::builder::support::assert_same_update;

#[test]
fn testSetCurrentDateAndTimestamp() -> Result<(), Thrown> {
    let update = Update::new(php_array![
        update::current_date(php_array![
            "lastModified" => true,
            "cancellation.date" => php_array!["$type" => "timestamp"],
        ])?,
        update::set(php_array!["cancellation.reason" => "user request", "status" => "D"])?,
    ])?;
    assert_same_update("update", "CurrentDateSetCurrentDateAndTimestamp", &update)
}
