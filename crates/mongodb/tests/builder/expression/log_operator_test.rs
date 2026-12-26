//! Upstream: mongodb/mongodb tests/Builder/Expression/LogOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "bitsNeeded" => expression::floor(expression::add(php_array![1, expression::log(expression::int_field_path("int")?, 2)?])?)?,
    ])?])?;
    assert_same_pipeline("expression", "LogExample", &pipeline)
}
