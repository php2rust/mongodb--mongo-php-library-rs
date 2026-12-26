//! Upstream: mongodb/mongodb tests/Builder/Expression/AllElementsTrueOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "responses" => 1,
        "isAllTrue" => expression::all_elements_true(expression::array_field_path("responses")?)?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline("expression", "AllElementsTrueExample", &pipeline)
}
