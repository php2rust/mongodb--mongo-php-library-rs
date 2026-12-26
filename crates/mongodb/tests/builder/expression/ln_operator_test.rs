//! Upstream: mongodb/mongodb tests/Builder/Expression/LnOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "x" => expression::number_field_path("year")?,
        "y" => expression::ln(expression::number_field_path("sales")?)?,
    ])?])?;
    assert_same_pipeline("expression", "LnExample", &pipeline)
}
