//! Upstream: mongodb/mongodb tests/Builder/Expression/ToArrayOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testConvertBinDataToArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "original" => expression::bin_data_field_path("v")?,
        "asArray" => expression::to_array(expression::bin_data_field_path("v")?)?,
    ])?])?;
    assert_same_pipeline("expression", "ToArrayConvertBinDataToArray", &pipeline)
}

#[test]
fn testConvertStringToArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "numbers" => expression::to_array("[1, 2, 3]")?,
        "documents" => expression::to_array(r#"[{"a": 1}, {"b": 2}]"#)?,
    ])?])?;
    assert_same_pipeline("expression", "ToArrayConvertStringToArray", &pipeline)
}
