//! Upstream: mongodb/mongodb tests/Builder/Expression/MetaOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testIndexKey() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["type" => "apparel"])?,
        stage::add_fields(php_array!["idxKey" => expression::meta("indexKey")?])?,
    ])?;
    assert_same_pipeline("expression", "MetaIndexKey", &pipeline)
}

#[test]
fn testTextScore() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::text(
            "cake",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?])?,
        stage::group(
            expression::meta("textScore")?,
            php_array!["count" => accumulator::sum(1)?],
        )?,
    ])?;
    assert_same_pipeline("expression", "MetaTextScore", &pipeline)
}
