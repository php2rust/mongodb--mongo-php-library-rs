//! Upstream: mongodb/mongodb tests/Builder/Query/ModOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testFloatingPointArguments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["qty" => query::r#mod(4.0, 0)?])?,
        stage::r#match(php_array!["qty" => query::r#mod(4.5, 0)?])?,
        stage::r#match(php_array!["qty" => query::r#mod(4.99, 0)?])?,
    ])?;
    assert_same_pipeline("query", "ModFloatingPointArguments", &pipeline)
}

#[test]
fn testUseModToSelectDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["qty" => query::r#mod(4, 0)?]
    )?])?;
    assert_same_pipeline("query", "ModUseModToSelectDocuments", &pipeline)
}
