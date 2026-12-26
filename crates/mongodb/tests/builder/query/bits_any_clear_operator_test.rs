//! Upstream: mongodb/mongodb tests/Builder/Query/BitsAnyClearOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, binary};

#[test]
fn testBinDataBitmask() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_any_clear(binary(&[0x30], 0))?]
    )?])?;
    assert_same_pipeline("query", "BitsAnyClearBinDataBitmask", &pipeline)
}

#[test]
fn testBitPositionArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_any_clear(php_array![1, 5])?]
    )?])?;
    assert_same_pipeline("query", "BitsAnyClearBitPositionArray", &pipeline)
}

#[test]
fn testIntegerBitmask() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["a" => query::bits_any_clear(35)?]
    )?])?;
    assert_same_pipeline("query", "BitsAnyClearIntegerBitmask", &pipeline)
}
