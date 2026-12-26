//! Upstream: mongodb/mongodb tests/Builder/Expression/BitXorOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::bit_xor(php_array![expression::long_field_path("a")?, expression::long_field_path("b")?])?,
    ])?])?;
    assert_same_pipeline("expression", "BitXorExample", &pipeline)
}
