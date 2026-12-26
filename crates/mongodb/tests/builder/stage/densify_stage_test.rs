//! Upstream: mongodb/mongodb tests/Builder/Stage/DensifyStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, TimeUnit, stage};

use crate::builder::support::{assert_same_pipeline, object, utc_date_time};

#[test]
fn testDensifictionWithPartitions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::densify(
        "altitude",
        object(php_array!["bounds" => "full", "step" => 200]),
        php_array!["variety"],
    )?])?;
    assert_same_pipeline("stage", "DensifyDensifictionWithPartitions", &pipeline)
}

#[test]
fn testDensifyTimeSeriesData() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::densify(
        "timestamp",
        object(php_array![
            "step" => 1,
            "unit" => TimeUnit::Hour,
            "bounds" => php_array![
                utc_date_time(1_621_296_000_000),
                utc_date_time(1_621_324_800_000),
            ],
        ]),
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "DensifyDensifyTimeSeriesData", &pipeline)
}
