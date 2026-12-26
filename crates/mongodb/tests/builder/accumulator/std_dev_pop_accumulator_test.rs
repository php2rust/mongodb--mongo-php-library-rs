//! Upstream: mongodb/mongodb tests/Builder/Accumulator/StdDevPopAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("quiz")?,
        php_array![
            "stdDev" => accumulator::std_dev_pop(expression::number_field_path("score")?)?,
        ],
    )?])?;
    assert_same_pipeline("accumulator", "StdDevPopUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "stdDevPopQuantityForState" => accumulator::output_window(
                accumulator::std_dev_pop(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "StdDevPopUseInSetWindowFieldsStage",
        &pipeline,
    )
}
