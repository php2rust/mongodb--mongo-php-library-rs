//! Upstream: mongodb/mongodb tests/Builder/Expression/SliceOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => 1,
        "threeFavorites" => expression::slice(
            expression::array_field_path("favorites")?,
            3,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SliceExample", &pipeline)
}
