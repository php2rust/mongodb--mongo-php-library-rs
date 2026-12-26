//! Upstream: mongodb/mongodb tests/Builder/Expression/SqrtOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "distance" => expression::sqrt(expression::add(php_array![
            expression::pow(
                expression::subtract(
                    expression::number_field_path("p2.y")?,
                    expression::number_field_path("p1.y")?,
                )?,
                2,
            )?,
            expression::pow(
                expression::subtract(
                    expression::number_field_path("p2.x")?,
                    expression::number_field_path("p1.x")?,
                )?,
                2,
            )?,
        ])?)?,
    ])?])?;
    assert_same_pipeline("expression", "SqrtExample", &pipeline)
}
