//! Upstream: mongodb/mongodb tests/Builder/Update/MaxOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::update;

use crate::builder::support::{assert_same_update, utc_date_time};

#[test]
fn testUseMaxToCompareDates() -> Result<(), Thrown> {
    let update = update::max(php_array!["dateExpired" => utc_date_time(1_380_499_200_000)])?;
    assert_same_update("update", "MaxUseMaxToCompareDates", &update)
}

#[test]
fn testUseMaxToCompareNumbers() -> Result<(), Thrown> {
    let update = update::max(php_array!["highScore" => 950])?;
    assert_same_update("update", "MaxUseMaxToCompareNumbers", &update)
}
