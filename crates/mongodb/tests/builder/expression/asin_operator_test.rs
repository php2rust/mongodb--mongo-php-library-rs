//! Upstream: mongodb/mongodb tests/Builder/Expression/AsinOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "angle_a" => expression::radians_to_degrees(expression::asin(expression::divide(
            expression::number_field_path("side_a")?,
            expression::number_field_path("hypotenuse")?,
        )?)?)?,
    ])?])?;
    assert_same_pipeline("expression", "AsinExample", &pipeline)
}
