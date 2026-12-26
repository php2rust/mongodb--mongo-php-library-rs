//! Upstream: mongodb/mongodb tests/Builder/Accumulator/LocfAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testFillMissingValuesWithTheLastObservedValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["time" => Sort::Asc]),
        object(php_array!["price" => accumulator::locf(expression::number_field_path("price")?)?]),
        Optional::Undefined,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "LocfFillMissingValuesWithTheLastObservedValue",
        &pipeline,
    )
}
