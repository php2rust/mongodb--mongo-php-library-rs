//! Upstream: mongodb/mongodb tests/Builder/Stage/MatchStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testEqualityMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array!["author" => "dave"])?])?;
    assert_same_pipeline("stage", "MatchEqualityMatch", &pipeline)
}

#[test]
fn testPerformACount() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::or(php_array![
            query::query(php_array!["score" => php_array![query::gt(70)?, query::lt(90)?]])?,
            query::query(php_array!["views" => query::gte(1000)?])?,
        ])?])?,
        stage::group(Value::Null, php_array!["count" => accumulator::sum(1)?])?,
    ])?;
    assert_same_pipeline("stage", "MatchPerformACount", &pipeline)
}
