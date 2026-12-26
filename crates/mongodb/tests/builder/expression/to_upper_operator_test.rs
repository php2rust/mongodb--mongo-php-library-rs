//! Upstream: mongodb/mongodb tests/Builder/Expression/ToUpperOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => expression::to_upper(expression::string_field_path("item")?)?,
        "description" => expression::to_upper(expression::string_field_path("description")?)?,
    ])?])?;
    assert_same_pipeline("expression", "ToUpperExample", &pipeline)
}
