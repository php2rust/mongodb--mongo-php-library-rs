//! Upstream: mongodb/mongodb tests/Builder/Query/RegexOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testPerformALIKEMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["sku" => query::regex("789$", Some(""))?]
    )?])?;
    assert_same_pipeline("query", "RegexPerformALIKEMatch", &pipeline)
}

#[test]
fn testPerformCaseInsensitiveRegularExpressionMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["sku" => query::regex("^ABC", Some("i"))?]
    )?])?;
    assert_same_pipeline(
        "query",
        "RegexPerformCaseInsensitiveRegularExpressionMatch",
        &pipeline,
    )
}
