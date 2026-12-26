//! Upstream: mongodb/mongodb tests/Builder/Accumulator/FirstAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::sort(php_array!["item" => Sort::Asc, "date" => Sort::Asc])?,
        stage::group(
            expression::field_path("item")?,
            php_array![
                "firstSale" => accumulator::first(expression::date_field_path("date")?)?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "FirstUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "firstOrderTypeForState" => accumulator::output_window(
                accumulator::first(expression::string_field_path("type")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "FirstUseInSetWindowFieldsStage", &pipeline)
}
