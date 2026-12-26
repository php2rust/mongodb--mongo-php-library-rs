//! Upstream: mongodb/mongodb tests/Builder/Accumulator/CountAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("state")?,
        php_array!["countNumberOfDocumentsForState" => accumulator::count()?],
    )?])?;
    assert_same_pipeline("accumulator", "CountUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "countNumberOfDocumentsForState" => accumulator::output_window(
                accumulator::count()?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "CountUseInSetWindowFieldsStage", &pipeline)
}
