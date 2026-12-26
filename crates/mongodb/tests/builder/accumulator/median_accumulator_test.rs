//! Upstream: mongodb/mongodb tests/Builder/Accumulator/MedianAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseMedianAsAnAccumulator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        Value::Null,
        php_array![
            "test01_median" => accumulator::median(
                expression::int_field_path("test01")?,
                "approximate",
            )?,
        ],
    )?])?;
    assert_same_pipeline("accumulator", "MedianUseMedianAsAnAccumulator", &pipeline)
}

#[test]
fn testUseMedianInASetWindowFieldStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set_window_fields(
            object(php_array!["test01" => Sort::Asc]),
            object(php_array![
                "test01_median" => accumulator::output_window(
                    accumulator::median(
                        expression::int_field_path("test01")?,
                        "approximate",
                    )?,
                    Optional::Undefined,
                    php_array![-3, 3],
                    Optional::Undefined,
                )?,
            ]),
            Optional::Undefined,
        )?,
        stage::project(php_array!["_id" => 0, "studentId" => 1, "test01_median" => 1])?,
    ])?;
    assert_same_pipeline(
        "accumulator",
        "MedianUseMedianInASetWindowFieldStage",
        &pipeline,
    )
}
