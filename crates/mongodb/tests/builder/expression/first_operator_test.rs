//! Upstream: mongodb/mongodb tests/Builder/Expression/FirstOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseInAddFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(
        php_array!["firstItem" => expression::first(expression::field_path("items")?)?]
    )?])?;
    assert_same_pipeline("expression", "FirstUseInAddFieldsStage", &pipeline)
}
