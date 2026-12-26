//! Upstream: mongodb/mongodb tests/Builder/Query/NotOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testRegularExpressions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["price" => query::not(regex("^p.*", ""))?]
    )?])?;
    assert_same_pipeline("query", "NotRegularExpressions", &pipeline)
}

#[test]
fn testSyntax() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["price" => query::not(query::gt(1.99)?)?]
    )?])?;
    assert_same_pipeline("query", "NotSyntax", &pipeline)
}
