//! Upstream: mongodb/mongodb tests/Builder/Accumulator/MinMaxScalerAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testNormalizeValuesWithCustomRange() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["a" => 1]),
        object(php_array![
            "scaled" => accumulator::min_max_scaler(
                expression::number_field_path("a")?,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            "scaledTo100" => accumulator::min_max_scaler(
                expression::number_field_path("a")?,
                0,
                100,
            )?,
        ]),
        Optional::Undefined,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "MinMaxScalerNormalizeValuesWithCustomRange",
        &pipeline,
    )
}
