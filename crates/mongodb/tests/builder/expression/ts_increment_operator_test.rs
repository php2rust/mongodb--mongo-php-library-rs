//! Upstream: mongodb/mongodb tests/Builder/Expression/TsIncrementOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testObtainTheIncrementingOrdinalFromATimestampField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "saleTimestamp" => 1,
        "saleIncrement" => expression::ts_increment(expression::timestamp_field_path("saleTimestamp")?)?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "TsIncrementObtainTheIncrementingOrdinalFromATimestampField",
        &pipeline,
    )
}

#[test]
fn testUseTsSecondInAChangeStreamCursorToMonitorCollectionChanges() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::eq(
            expression::r#mod(
                expression::ts_increment(expression::timestamp_field_path("clusterTime")?)?,
                2,
            )?,
            0,
        )?
    )?])?])?;
    assert_same_pipeline(
        "expression",
        "TsIncrementUseTsSecondInAChangeStreamCursorToMonitorCollectionChanges",
        &pipeline,
    )
}
