//! Upstream: mongodb/mongodb tests/Builder/Accumulator/PushAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::sort(php_array!["date" => Sort::Asc, "item" => Sort::Asc])?,
        stage::group(
            object(php_array![
                "day" => expression::day_of_year(
                    expression::date_field_path("date")?,
                    Optional::Undefined,
                )?,
                "year" => expression::year(
                    expression::date_field_path("date")?,
                    Optional::Undefined,
                )?,
            ]),
            php_array![
                "itemsSold" => accumulator::push(object(php_array![
                    "item" => expression::field_path("item")?,
                    "quantity" => expression::int_field_path("quantity")?,
                ]))?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "PushUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "quantitiesForState" => accumulator::output_window(
                accumulator::push(expression::number_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "PushUseInSetWindowFieldsStage", &pipeline)
}
