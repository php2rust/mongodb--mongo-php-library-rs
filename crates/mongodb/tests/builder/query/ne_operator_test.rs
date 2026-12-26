//! Upstream: mongodb/mongodb tests/Builder/Query/NeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testMatchDocumentFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["quantity" => query::ne(20)?]
    )?])?;
    assert_same_pipeline("query", "NeMatchDocumentFields", &pipeline)
}
