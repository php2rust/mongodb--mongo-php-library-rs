//! Upstream: mongodb/mongodb tests/Builder/Expression/CondOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "discount" => expression::cond(
            expression::gte(expression::int_field_path("qty")?, 250)?,
            30,
            20,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "CondExample", &pipeline)
}
