//! Upstream: mongodb/mongodb tests/Builder/Expression/IndexOfBytesOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "byteLocation" => expression::index_of_bytes(
            expression::string_field_path("item")?,
            "foo",
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "IndexOfBytesExample", &pipeline)
}
