//! Upstream: mongodb/mongodb tests/Builder/Update/MinOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::{assert_same_update, utc_date_time};

#[test]
fn testUseMinToCompareDates() -> Result<(), Thrown> {
    let update = update::min(php_array!["dateEntered" => utc_date_time(1_380_067_200_000)])?;
    assert_same_update("update", "MinUseMinToCompareDates", &update)
}

#[test]
fn testUseMinToCompareNumbers() -> Result<(), Thrown> {
    let update = update::min(php_array!["lowScore" => 150])?;
    assert_same_update("update", "MinUseMinToCompareNumbers", &update)
}
