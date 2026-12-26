//! Upstream: mongodb/mongodb tests/Builder/Expression/Log10OperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "pH" => expression::multiply(php_array![-1, expression::log10(expression::number_field_path("H3O")?)?])?,
    ])?])?;
    assert_same_pipeline("expression", "Log10Example", &pipeline)
}
