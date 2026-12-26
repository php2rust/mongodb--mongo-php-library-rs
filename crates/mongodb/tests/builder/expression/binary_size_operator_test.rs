//! Upstream: mongodb/mongodb tests/Builder/Expression/BinarySizeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => expression::string_field_path("name")?,
        "imageSize" => expression::binary_size(expression::bin_data_field_path("binary")?)?,
    ])?])?;
    assert_same_pipeline("expression", "BinarySizeExample", &pipeline)
}
