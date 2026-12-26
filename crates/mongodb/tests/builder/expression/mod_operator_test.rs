//! Upstream: mongodb/mongodb tests/Builder/Expression/ModOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "remainder" => expression::r#mod(
            expression::int_field_path("hours")?,
            expression::int_field_path("tasks")?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ModExample", &pipeline)
}
