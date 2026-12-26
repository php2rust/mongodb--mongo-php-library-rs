//! Upstream: mongodb/mongodb tests/Builder/Expression/MultiplyOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "date" => 1,
        "item" => 1,
        "total" => expression::multiply(php_array![
            expression::int_field_path("price")?,
            expression::int_field_path("quantity")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "MultiplyExample", &pipeline)
}
