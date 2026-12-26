//! Upstream: mongodb/mongodb tests/Builder/Query/BitsAllSetOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, binary};

#[test]
fn testBinDataBitmask() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_all_set(binary(&[0x30], 0))?]
    )?])?;
    assert_same_pipeline("query", "BitsAllSetBinDataBitmask", &pipeline)
}

#[test]
fn testBitPositionArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_all_set(php_array![1, 5])?]
    )?])?;
    assert_same_pipeline("query", "BitsAllSetBitPositionArray", &pipeline)
}

#[test]
fn testIntegerBitmask() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_all_set(50)?]
    )?])?;
    assert_same_pipeline("query", "BitsAllSetIntegerBitmask", &pipeline)
}
