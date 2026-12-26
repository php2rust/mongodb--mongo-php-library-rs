//! Upstream: mongodb/mongodb tests/Builder/Stage/CollStatsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testCountField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::coll_stats(
        Optional::Undefined,
        Optional::Undefined,
        object(php_array![]),
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "CollStatsCountField", &pipeline)
}

#[test]
fn testLatencyStatsDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::coll_stats(
        object(php_array!["histograms" => true]),
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "CollStatsLatencyStatsDocument", &pipeline)
}

#[test]
fn testQueryExecStatsDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::coll_stats(
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        object(php_array![]),
    )?])?;
    assert_same_pipeline("stage", "CollStatsQueryExecStatsDocument", &pipeline)
}

#[test]
fn testStorageStatsDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::coll_stats(
        Optional::Undefined,
        object(php_array![]),
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "CollStatsStorageStatsDocument", &pipeline)
}
