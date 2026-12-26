//! Upstream: mongodb/mongodb tests/Builder/Expression/TsSecondOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testObtainTheNumberOfSecondsFromATimestampField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "saleTimestamp" => 1,
        "saleSeconds" => expression::ts_second(expression::timestamp_field_path("saleTimestamp")?)?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "TsSecondObtainTheNumberOfSecondsFromATimestampField",
        &pipeline,
    )
}

#[test]
fn testUseTsSecondInAChangeStreamCursorToMonitorCollectionChanges() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "clusterTimeSeconds" => expression::ts_second(expression::timestamp_field_path("clusterTime")?)?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "TsSecondUseTsSecondInAChangeStreamCursorToMonitorCollectionChanges",
        &pipeline,
    )
}
