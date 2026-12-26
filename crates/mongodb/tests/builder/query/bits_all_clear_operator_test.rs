//! Upstream: mongodb/mongodb tests/Builder/Query/BitsAllClearOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, binary};

#[test]
fn testBinDataBitmask() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_all_clear(binary(&[0x20], 0))?]
    )?])?;
    assert_same_pipeline("query", "BitsAllClearBinDataBitmask", &pipeline)
}

#[test]
fn testBitPositionArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_all_clear(php_array![1, 5])?]
    )?])?;
    assert_same_pipeline("query", "BitsAllClearBitPositionArray", &pipeline)
}

#[test]
fn testIntegerBitmask() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_all_clear(35)?]
    )?])?;
    assert_same_pipeline("query", "BitsAllClearIntegerBitmask", &pipeline)
}
