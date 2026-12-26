//! Upstream: mongodb/mongodb tests/Builder/Query/NinOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSelectOnElementsNotInAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["tags" => query::nin(php_array!["school"])?]
    )?])?;
    assert_same_pipeline("query", "NinSelectOnElementsNotInAnArray", &pipeline)
}

#[test]
fn testSelectOnUnmatchingDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["quantity" => query::nin(php_array![5, 15])?]
    )?])?;
    assert_same_pipeline("query", "NinSelectOnUnmatchingDocuments", &pipeline)
}
