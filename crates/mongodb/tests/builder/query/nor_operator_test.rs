//! Upstream: mongodb/mongodb tests/Builder/Query/NorOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAdditionalComparisons() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::nor(
        php_array![
            query::query(php_array!["price" => 1.99])?,
            query::query(php_array!["qty" => query::lt(20)?])?,
            query::query(php_array!["sale" => true])?,
        ]
    )?])?])?;
    assert_same_pipeline("query", "NorAdditionalComparisons", &pipeline)
}

#[test]
fn testNorAndExists() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::nor(
        php_array![
            query::query(php_array!["price" => 1.99])?,
            query::query(php_array!["price" => query::exists(false)?])?,
            query::query(php_array!["sale" => true])?,
            query::query(php_array!["sale" => query::exists(false)?])?,
        ]
    )?])?])?;
    assert_same_pipeline("query", "NorNorAndExists", &pipeline)
}

#[test]
fn testQueryWithTwoExpressions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::nor(
        php_array![
            query::query(php_array!["price" => 1.99])?,
            query::query(php_array!["sale" => true])?,
        ]
    )?])?])?;
    assert_same_pipeline("query", "NorQueryWithTwoExpressions", &pipeline)
}
