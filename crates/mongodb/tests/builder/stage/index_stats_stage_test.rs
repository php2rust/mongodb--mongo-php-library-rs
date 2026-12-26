//! Upstream: mongodb/mongodb tests/Builder/Stage/IndexStatsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::index_stats()?])?;
    assert_same_pipeline("stage", "IndexStatsExample", &pipeline)
}
