//! Upstream: mongodb/mongodb tests/Builder/Expression/DateTruncOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, TimeUnit, accumulator, expression, stage,
};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testTruncateOrderDatesAndObtainQuantitySumInAGroupPipelineStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        object(php_array![
            "truncatedOrderDate" => expression::date_trunc(
                expression::date_field_path("orderDate")?,
                TimeUnit::Month,
                6,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        php_array![
            "sumQuantity" => accumulator::sum(expression::int_field_path("quantity")?)?,
        ],
    )?])?;
    assert_same_pipeline(
        "expression",
        "DateTruncTruncateOrderDatesAndObtainQuantitySumInAGroupPipelineStage",
        &pipeline,
    )
}

#[test]
fn testTruncateOrderDatesInAProjectPipelineStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 1,
        "orderDate" => 1,
        "truncatedOrderDate" => expression::date_trunc(
            expression::date_field_path("orderDate")?,
            TimeUnit::Week,
            2,
            "America/Los_Angeles",
            "Monday",
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "DateTruncTruncateOrderDatesInAProjectPipelineStage",
        &pipeline,
    )
}
