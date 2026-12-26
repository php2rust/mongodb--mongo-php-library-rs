//! Upstream: mongodb/mongodb tests/Builder/Expression/FloorOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "value" => 1,
        "floorValue" => expression::floor(expression::number_field_path("value")?)?,
    ])?])?;
    assert_same_pipeline("expression", "FloorExample", &pipeline)
}
