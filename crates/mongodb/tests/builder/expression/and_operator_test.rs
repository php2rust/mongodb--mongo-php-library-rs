//! Upstream: mongodb/mongodb tests/Builder/Expression/AndOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "qty" => 1,
        "result" => expression::and(php_array![
            expression::gt(expression::number_field_path("qty")?, 100)?,
            expression::lt(expression::number_field_path("qty")?, 250)?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "AndExample", &pipeline)
}
