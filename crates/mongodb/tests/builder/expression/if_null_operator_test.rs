//! Upstream: mongodb/mongodb tests/Builder/Expression/IfNullOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testMultipleInputExpressions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "value" => expression::if_null(php_array![
            expression::field_path("description")?,
            expression::field_path("quantity")?,
            "Unspecified",
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "IfNullMultipleInputExpressions", &pipeline)
}

#[test]
fn testSingleInputExpression() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "description" => expression::if_null(php_array![expression::field_path("description")?, "Unspecified"])?,
    ])?])?;
    assert_same_pipeline("expression", "IfNullSingleInputExpression", &pipeline)
}
