//! Upstream: mongodb/mongodb tests/Builder/Expression/LteOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "qty" => 1,
        "qtyLte250" => expression::lte(expression::number_field_path("qty")?, 250)?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline("expression", "LteExample", &pipeline)
}
