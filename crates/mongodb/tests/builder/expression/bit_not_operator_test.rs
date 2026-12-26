//! Upstream: mongodb/mongodb tests/Builder/Expression/BitNotOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(
        php_array!["result" => expression::bit_not(expression::long_field_path("a")?)?]
    )?])?;
    assert_same_pipeline("expression", "BitNotExample", &pipeline)
}
