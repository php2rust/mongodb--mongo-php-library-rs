//! Upstream: mongodb/mongodb tests/Builder/Expression/IndexOfArrayOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "index" => expression::index_of_array(
            expression::array_field_path("items")?,
            2,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "IndexOfArrayExample", &pipeline)
}
