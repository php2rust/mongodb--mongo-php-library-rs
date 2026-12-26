//! Upstream: mongodb/mongodb tests/Builder/Query/ExistsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExistsAndNotEqualTo() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["qty" => php_array![query::exists(true)?, query::nin(php_array![5, 15])?]]
    )?])?;
    assert_same_pipeline("query", "ExistsExistsAndNotEqualTo", &pipeline)
}

#[test]
fn testMissingField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["qty" => query::exists(false)?]
    )?])?;
    assert_same_pipeline("query", "ExistsMissingField", &pipeline)
}

#[test]
fn testNullValues() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["qty" => query::exists(true)?]
    )?])?;
    assert_same_pipeline("query", "ExistsNullValues", &pipeline)
}
