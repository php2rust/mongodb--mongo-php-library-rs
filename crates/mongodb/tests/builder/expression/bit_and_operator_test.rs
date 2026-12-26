//! Upstream: mongodb/mongodb tests/Builder/Expression/BitAndOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, int64};

#[test]
fn testBitwiseANDWithALongAndInteger() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::bit_and(php_array![expression::long_field_path("a")?, int64(63)])?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "BitAndBitwiseANDWithALongAndInteger",
        &pipeline,
    )
}

#[test]
fn testBitwiseANDWithTwoIntegers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::bit_and(php_array![expression::int_field_path("a")?, expression::int_field_path("b")?])?,
    ])?])?;
    assert_same_pipeline("expression", "BitAndBitwiseANDWithTwoIntegers", &pipeline)
}
