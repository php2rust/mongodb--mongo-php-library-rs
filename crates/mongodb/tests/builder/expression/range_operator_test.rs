//! Upstream: mongodb/mongodb tests/Builder/Expression/RangeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "Rest stops" => expression::range(0, expression::int_field_path("distance")?, 25)?,
        "_id" => 0,
        "city" => 1,
    ])?])?;
    assert_same_pipeline("expression", "RangeExample", &pipeline)
}
