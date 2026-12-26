//! Upstream: mongodb/mongodb tests/Builder/Expression/BitOrOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, int64};

#[test]
fn testBitwiseORWithALongAndInteger() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::bit_or(php_array![expression::long_field_path("a")?, int64(63)])?,
    ])?])?;
    assert_same_pipeline("expression", "BitOrBitwiseORWithALongAndInteger", &pipeline)
}

#[test]
fn testBitwiseORWithTwoIntegers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::bit_or(php_array![expression::int_field_path("a")?, expression::int_field_path("b")?])?,
    ])?])?;
    assert_same_pipeline("expression", "BitOrBitwiseORWithTwoIntegers", &pipeline)
}
