//! Upstream: mongodb/mongodb tests/Builder/Expression/SubstrCPOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSingleByteAndMultibyteCharacterSet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => 1,
        "menuCode" => expression::substr_cp(expression::string_field_path("name")?, 0, 3)?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "SubstrCPSingleByteAndMultibyteCharacterSet",
        &pipeline,
    )
}

#[test]
fn testSingleByteCharacterSet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "yearSubstring" => expression::substr_cp(
            expression::string_field_path("quarter")?,
            0,
            2,
        )?,
        "quarterSubtring" => expression::substr_cp(
            expression::string_field_path("quarter")?,
            2,
            expression::subtract(
                expression::str_len_cp(expression::string_field_path("quarter")?)?,
                2,
            )?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SubstrCPSingleByteCharacterSet", &pipeline)
}
