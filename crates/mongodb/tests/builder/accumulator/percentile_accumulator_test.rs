//! Upstream: mongodb/mongodb tests/Builder/Accumulator/PercentileAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testCalculateASingleValueAsAnAccumulator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        Value::Null,
        php_array![
            "test01_percentiles" => accumulator::percentile(
                expression::number_field_path("test01")?,
                php_array![0.95],
                "approximate",
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "PercentileCalculateASingleValueAsAnAccumulator",
        &pipeline,
    )
}

#[test]
fn testCalculateMultipleValuesAsAnAccumulator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        Value::Null,
        php_array![
            "test01_percentiles" => accumulator::percentile(
                expression::number_field_path("test01")?,
                php_array![0.5, 0.75, 0.9, 0.95],
                "approximate",
            )?,
            "test02_percentiles" => accumulator::percentile(
                expression::number_field_path("test02")?,
                php_array![0.5, 0.75, 0.9, 0.95],
                "approximate",
            )?,
            "test03_percentiles" => accumulator::percentile(
                expression::number_field_path("test03")?,
                php_array![0.5, 0.75, 0.9, 0.95],
                "approximate",
            )?,
            "test03_percent_alt" => accumulator::percentile(
                expression::number_field_path("test03")?,
                php_array![0.9, 0.5, 0.75, 0.95],
                "approximate",
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "PercentileCalculateMultipleValuesAsAnAccumulator",
        &pipeline,
    )
}

#[test]
fn testUsePercentileInASetWindowFieldStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set_window_fields(
            object(php_array!["test01" => Sort::Asc]),
            object(php_array![
                "test01_95percentile" => accumulator::output_window(
                    accumulator::percentile(
                        expression::number_field_path("test01")?,
                        php_array![0.95],
                        "approximate",
                    )?,
                    Optional::Undefined,
                    php_array![-3, 3],
                    Optional::Undefined,
                )?,
            ]),
            Optional::Undefined,
        )?,
        stage::project(php_array!["_id" => 0, "studentId" => 1, "test01_95percentile" => 1])?,
    ])?;
    assert_same_pipeline(
        "accumulator",
        "PercentileUsePercentileInASetWindowFieldStage",
        &pipeline,
    )
}
