//! Upstream: mongodb/mongodb tests/Builder/Stage/FillStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testFillDataForDistinctPartitions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::fill(
        object(php_array!["score" => object(php_array!["method" => "locf"])]),
        object(php_array!["restaurant" => expression::string_field_path("restaurant")?]),
        Optional::Undefined,
        object(php_array!["date" => Sort::Asc]),
    )?])?;
    assert_same_pipeline("stage", "FillFillDataForDistinctPartitions", &pipeline)
}

#[test]
fn testFillMissingFieldValuesBasedOnTheLastObservedValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::fill(
        object(php_array!["score" => object(php_array!["method" => "locf"])]),
        Optional::Undefined,
        Optional::Undefined,
        object(php_array!["date" => Sort::Asc]),
    )?])?;
    assert_same_pipeline(
        "stage",
        "FillFillMissingFieldValuesBasedOnTheLastObservedValue",
        &pipeline,
    )
}

#[test]
fn testFillMissingFieldValuesWithAConstantValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::fill(
        object(php_array![
            "bootsSold" => object(php_array!["value" => 0]),
            "sandalsSold" => object(php_array!["value" => 0]),
            "sneakersSold" => object(php_array!["value" => 0]),
        ]),
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline(
        "stage",
        "FillFillMissingFieldValuesWithAConstantValue",
        &pipeline,
    )
}

#[test]
fn testFillMissingFieldValuesWithLinearInterpolation() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::fill(
        object(php_array!["price" => object(php_array!["method" => "linear"])]),
        Optional::Undefined,
        Optional::Undefined,
        object(php_array!["time" => Sort::Asc]),
    )?])?;
    assert_same_pipeline(
        "stage",
        "FillFillMissingFieldValuesWithLinearInterpolation",
        &pipeline,
    )
}

#[test]
fn testIndicateIfAFieldWasPopulatedUsingFill() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set(php_array![
            "valueExisted" => expression::if_null(php_array![
                expression::to_bool(expression::to_string(expression::field_path("score")?)?)?,
                false,
            ])?,
        ])?,
        stage::fill(
            object(php_array!["score" => object(php_array!["method" => "locf"])]),
            Optional::Undefined,
            Optional::Undefined,
            object(php_array!["date" => Sort::Asc]),
        )?,
    ])?;
    assert_same_pipeline(
        "stage",
        "FillIndicateIfAFieldWasPopulatedUsingFill",
        &pipeline,
    )
}
