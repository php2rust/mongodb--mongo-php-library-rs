//! Upstream: mongodb/mongodb tests/Builder/Expression/SubstrOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "yearSubstring" => expression::substr(
            expression::string_field_path("quarter")?,
            0,
            2,
        )?,
        "quarterSubtring" => expression::substr(
            expression::string_field_path("quarter")?,
            2,
            -1,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SubstrExample", &pipeline)
}
