//! Upstream: mongodb/mongodb tests/Builder/Expression/RadiansToDegreesOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "angle_a_deg" => expression::radians_to_degrees(expression::number_field_path("angle_a")?)?,
        "angle_b_deg" => expression::radians_to_degrees(expression::number_field_path("angle_b")?)?,
        "angle_c_deg" => expression::radians_to_degrees(expression::number_field_path("angle_c")?)?,
    ])?])?;
    assert_same_pipeline("expression", "RadiansToDegreesExample", &pipeline)
}
