//! Upstream: mongodb/mongodb tests/Builder/Expression/AddOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAddNumbers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "total" => expression::add(php_array![expression::field_path("price")?, expression::field_path("fee")?])?,
    ])?])?;
    assert_same_pipeline("expression", "AddAddNumbers", &pipeline)
}

#[test]
fn testPerformAdditionOnADate() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "billing_date" => expression::add(php_array![expression::field_path("date")?, 3 * 24 * 60 * 60000])?,
    ])?])?;
    assert_same_pipeline("expression", "AddPerformAdditionOnADate", &pipeline)
}
