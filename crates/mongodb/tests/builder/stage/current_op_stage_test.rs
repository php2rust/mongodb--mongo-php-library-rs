//! Upstream: mongodb/mongodb tests/Builder/Stage/CurrentOpStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testInactiveSessions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::current_op(
            true,
            Optional::Undefined,
            Optional::Undefined,
            true,
            Optional::Undefined,
        )?,
        stage::r#match(php_array!["active" => false, "transaction" => query::exists(true)?])?,
    ])?;
    assert_same_pipeline("stage", "CurrentOpInactiveSessions", &pipeline)
}

#[test]
fn testSampledQueries() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::current_op(
            true,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            true,
        )?,
        stage::r#match(php_array!["desc" => "query analyzer"])?,
    ])?;
    assert_same_pipeline("stage", "CurrentOpSampledQueries", &pipeline)
}
