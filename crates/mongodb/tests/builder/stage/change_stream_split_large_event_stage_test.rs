//! Upstream: mongodb/mongodb tests/Builder/Stage/ChangeStreamSplitLargeEventStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::change_stream_split_large_event()?])?;
    assert_same_pipeline("stage", "ChangeStreamSplitLargeEventExample", &pipeline)
}
