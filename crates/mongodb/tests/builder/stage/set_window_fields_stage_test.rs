//! Upstream: mongodb/mongodb tests/Builder/Stage/SetWindowFieldsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, Sort, TimeUnit, accumulator, expression, stage,
};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testRangeWindowExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["price" => Sort::Asc]),
        object(php_array![
            "quantityFromSimilarOrders" => accumulator::output_window(
                accumulator::sum(expression::number_field_path("quantity")?)?,
                Optional::Undefined,
                php_array![-10, 10],
                Optional::Undefined,
            )?,
        ]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline("stage", "SetWindowFieldsRangeWindowExample", &pipeline)
}

#[test]
fn testUseATimeRangeWindowWithANegativeUpperBound() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "recentOrders" => accumulator::output_window(
                accumulator::push(expression::date_field_path("orderDate")?)?,
                Optional::Undefined,
                php_array!["unbounded", -10],
                TimeUnit::Month,
            )?,
        ]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "SetWindowFieldsUseATimeRangeWindowWithANegativeUpperBound",
        &pipeline,
    )
}

#[test]
fn testUseATimeRangeWindowWithAPositiveUpperBound() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "recentOrders" => accumulator::output_window(
                accumulator::push(expression::date_field_path("orderDate")?)?,
                Optional::Undefined,
                php_array!["unbounded", 10],
                TimeUnit::Month,
            )?,
        ]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "SetWindowFieldsUseATimeRangeWindowWithAPositiveUpperBound",
        &pipeline,
    )
}

#[test]
fn testUseDocumentsWindowToObtainCumulativeAndMaximumQuantityForEachYear() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "cumulativeQuantityForYear" => accumulator::output_window(
                accumulator::sum(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
            "maximumQuantityForYear" => accumulator::output_window(
                accumulator::max(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "unbounded"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::year(
            expression::date_field_path("orderDate")?,
            Optional::Undefined
        )?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "SetWindowFieldsUseDocumentsWindowToObtainCumulativeAndMaximumQuantityForEachYear",
        &pipeline,
    )
}

#[test]
fn testUseDocumentsWindowToObtainCumulativeQuantityForEachState() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "cumulativeQuantityForState" => accumulator::output_window(
                accumulator::sum(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "SetWindowFieldsUseDocumentsWindowToObtainCumulativeQuantityForEachState",
        &pipeline,
    )
}

#[test]
fn testUseDocumentsWindowToObtainCumulativeQuantityForEachYear() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "cumulativeQuantityForYear" => accumulator::output_window(
                accumulator::sum(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::year(
            expression::date_field_path("orderDate")?,
            Optional::Undefined
        )?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "SetWindowFieldsUseDocumentsWindowToObtainCumulativeQuantityForEachYear",
        &pipeline,
    )
}

#[test]
fn testUseDocumentsWindowToObtainMovingAverageQuantityForEachYear() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "averageQuantity" => accumulator::output_window(
                accumulator::avg(expression::number_field_path("quantity")?)?,
                php_array![-1, 0],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::year(
            expression::date_field_path("orderDate")?,
            Optional::Undefined
        )?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "SetWindowFieldsUseDocumentsWindowToObtainMovingAverageQuantityForEachYear",
        &pipeline,
    )
}
