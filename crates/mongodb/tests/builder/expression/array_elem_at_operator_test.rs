//! Upstream: mongodb/mongodb tests/Builder/Expression/ArrayElemAtOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => 1,
        "first" => expression::array_elem_at(
            expression::array_field_path("favorites")?,
            0,
        )?,
        "last" => expression::array_elem_at(
            expression::array_field_path("favorites")?,
            -1,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ArrayElemAtExample", &pipeline)
}
