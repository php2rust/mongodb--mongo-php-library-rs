//! Upstream: mongodb/mongodb tests/Builder/Stage/CountStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["score" => query::gt(80)?])?,
        stage::count("passing_scores")?,
    ])?;
    assert_same_pipeline("stage", "CountExample", &pipeline)
}
