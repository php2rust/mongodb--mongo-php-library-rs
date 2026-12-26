//! Upstream: mongodb/mongodb tests/Builder/Accumulator/IntegralAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, Sort, TimeUnit, accumulator, expression, stage,
};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["timeStamp" => Sort::Asc]),
        object(php_array![
            "powerMeterKilowattHours" => accumulator::output_window(
                accumulator::integral(
                    expression::number_field_path("kilowatts")?,
                    TimeUnit::Hour,
                )?,
                Optional::Undefined,
                php_array!["unbounded", "current"],
                TimeUnit::Hour,
            )?,
        ]),
        expression::string_field_path("powerMeterID")?,
    )?])?;
    assert_same_pipeline("accumulator", "IntegralExample", &pipeline)
}
