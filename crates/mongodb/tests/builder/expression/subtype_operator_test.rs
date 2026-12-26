//! Upstream: mongodb/mongodb tests/Builder/Expression/SubtypeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::subtype(expression::bin_data_field_path("myBinDataField")?)?,
    ])?])?;
    assert_same_pipeline("expression", "SubtypeExample", &pipeline)
}
