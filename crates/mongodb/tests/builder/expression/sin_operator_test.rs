//! Upstream: mongodb/mongodb tests/Builder/Expression/SinOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "side_b" => expression::multiply(php_array![
            expression::sin(expression::degrees_to_radians(expression::number_field_path("angle_a")?)?)?,
            expression::number_field_path("hypotenuse")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "SinExample", &pipeline)
}
