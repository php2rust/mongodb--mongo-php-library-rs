//! Upstream: mongodb/mongodb tests/Builder/Expression/ReplaceOneOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => expression::replace_one(
            expression::string_field_path("item")?,
            "blue paint",
            "red paint",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ReplaceOneExample", &pipeline)
}

#[test]
fn testReplaceUsingRegex() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => expression::replace_one(
            expression::string_field_path("item")?,
            regex("\\bblue paint\\b", ""),
            "red paint",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ReplaceOneReplaceUsingRegex", &pipeline)
}
