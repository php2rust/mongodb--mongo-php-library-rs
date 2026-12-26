//! Upstream: mongodb/mongodb tests/Builder/Accumulator/ExpMovingAvgAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExponentialMovingAverageUsingAlpha() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["date" => Sort::Asc]),
        object(php_array![
            "expMovingAvgForStock" => accumulator::exp_moving_avg(
                expression::number_field_path("price")?,
                Optional::Undefined,
                0.75,
            )?,
        ]),
        expression::string_field_path("stock")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "ExpMovingAvgExponentialMovingAverageUsingAlpha",
        &pipeline,
    )
}

#[test]
fn testExponentialMovingAverageUsingN() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["date" => Sort::Asc]),
        object(php_array![
            "expMovingAvgForStock" => accumulator::exp_moving_avg(
                expression::number_field_path("price")?,
                2,
                Optional::Undefined,
            )?,
        ]),
        expression::string_field_path("stock")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "ExpMovingAvgExponentialMovingAverageUsingN",
        &pipeline,
    )
}
