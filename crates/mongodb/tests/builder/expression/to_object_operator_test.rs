//! Upstream: mongodb/mongodb tests/Builder/Expression/ToObjectOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testConvertStringToObject() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "parsedConfig" => expression::to_object(expression::field_path("config")?)?,
    ])?])?;
    assert_same_pipeline("expression", "ToObjectConvertStringToObject", &pipeline)
}
