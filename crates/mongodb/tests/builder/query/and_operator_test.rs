//! Upstream: mongodb/mongodb tests/Builder/Query/AndOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testANDQueriesWithMultipleExpressionsSpecifyingTheSameField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::and(
        php_array![
            query::query(php_array!["price" => query::ne(1.99)?])?,
            query::query(php_array!["price" => query::exists(true)?])?,
        ]
    )?])?])?;
    assert_same_pipeline(
        "query",
        "AndANDQueriesWithMultipleExpressionsSpecifyingTheSameField",
        &pipeline,
    )
}

#[test]
fn testANDQueriesWithMultipleExpressionsSpecifyingTheSameOperator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::and(
        php_array![
            query::or(php_array![
                query::query(php_array!["qty" => query::lt(10)?])?,
                query::query(php_array!["qty" => query::gt(50)?])?,
            ])?,
            query::or(php_array![
                query::query(php_array!["sale" => true])?,
                query::query(php_array!["price" => query::lt(5)?])?,
            ])?,
        ]
    )?])?])?;
    assert_same_pipeline(
        "query",
        "AndANDQueriesWithMultipleExpressionsSpecifyingTheSameOperator",
        &pipeline,
    )
}
