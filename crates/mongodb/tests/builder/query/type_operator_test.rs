//! Upstream: mongodb/mongodb tests/Builder/Query/TypeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testQueryingByArrayType() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["zipCode" => query::r#type(php_array!["array"])?]
    )?])?;
    assert_same_pipeline("query", "TypeQueryingByArrayType", &pipeline)
}

#[test]
fn testQueryingByDataType() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["zipCode" => query::r#type(php_array![2])?])?,
        stage::r#match(php_array!["zipCode" => query::r#type(php_array!["string"])?])?,
        stage::r#match(php_array!["zipCode" => query::r#type(php_array![1])?])?,
        stage::r#match(php_array!["zipCode" => query::r#type(php_array!["double"])?])?,
        stage::r#match(php_array!["zipCode" => query::r#type(php_array!["number"])?])?,
    ])?;
    assert_same_pipeline("query", "TypeQueryingByDataType", &pipeline)
}

#[test]
fn testQueryingByMinKeyAndMaxKey() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["zipCode" => query::r#type(php_array!["minKey"])?])?,
        stage::r#match(php_array!["zipCode" => query::r#type(php_array!["maxKey"])?])?,
    ])?;
    assert_same_pipeline("query", "TypeQueryingByMinKeyAndMaxKey", &pipeline)
}

#[test]
fn testQueryingByMultipleDataType() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["zipCode" => query::r#type(php_array![2, 1])?])?,
        stage::r#match(php_array!["zipCode" => query::r#type(php_array!["string", "double"])?])?,
    ])?;
    assert_same_pipeline("query", "TypeQueryingByMultipleDataType", &pipeline)
}
