//! Upstream: mongodb/mongodb tests/Builder/Query/OrOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testErrorHandling() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::or(
        php_array![
            query::query(php_array!["x" => query::eq(0)?])?,
            query::expr(expression::eq(
                expression::divide(1, expression::int_field_path("x")?)?,
                3
            )?)?,
        ]
    )?])?])?;
    assert_same_pipeline("query", "OrErrorHandling", &pipeline)
}

#[test]
fn testOrClauses() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::or(
        php_array![
            query::query(php_array!["quantity" => query::lt(20)?])?,
            query::query(php_array!["price" => 10])?,
        ]
    )?])?])?;
    assert_same_pipeline("query", "OrOrClauses", &pipeline)
}
