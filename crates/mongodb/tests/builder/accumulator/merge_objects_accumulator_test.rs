//! Upstream: mongodb/mongodb tests/Builder/Accumulator/MergeObjectsAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testMergeObjectsAsAnAccumulator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("item")?,
        php_array![
            "mergedSales" => accumulator::merge_objects(expression::field_path("quantity")?)?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "MergeObjectsMergeObjectsAsAnAccumulator",
        &pipeline,
    )
}
