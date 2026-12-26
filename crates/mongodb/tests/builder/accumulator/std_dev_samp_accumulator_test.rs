//! Upstream: mongodb/mongodb tests/Builder/Accumulator/StdDevSampAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::sample(100)?,
        stage::group(
            Value::Null,
            php_array![
                "ageStdDev" => accumulator::std_dev_samp(expression::number_field_path("age")?)?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "StdDevSampUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "stdDevSampQuantityForState" => accumulator::output_window(
                accumulator::std_dev_samp(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "StdDevSampUseInSetWindowFieldsStage",
        &pipeline,
    )
}
