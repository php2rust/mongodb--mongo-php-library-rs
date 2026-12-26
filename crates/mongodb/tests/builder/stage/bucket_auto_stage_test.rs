//! Upstream: mongodb/mongodb tests/Builder/Stage/BucketAutoStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSingleFacetAggregation() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::bucket_auto(
        expression::field_path("price")?,
        4,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "BucketAutoSingleFacetAggregation", &pipeline)
}
