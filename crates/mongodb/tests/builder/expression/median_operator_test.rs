//! Upstream: mongodb/mongodb tests/Builder/Expression/MedianOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseMedianInAProjectStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "studentId" => 1,
        "testMedians" => expression::median(
            php_array![
                expression::number_field_path("test01")?,
                expression::number_field_path("test02")?,
                expression::number_field_path("test03")?,
            ],
            "approximate",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "MedianUseMedianInAProjectStage", &pipeline)
}
