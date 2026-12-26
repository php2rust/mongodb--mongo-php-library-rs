//! Upstream: mongodb/mongodb tests/Builder/Accumulator/SumAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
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
            "totalAmount" => accumulator::sum(expression::multiply(php_array![
                expression::number_field_path("price")?,
                expression::int_field_path("quantity")?,
            ])?)?,
            "count" => accumulator::sum(1)?,
        ],
    )?])?;
    assert_same_pipeline("accumulator", "SumUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "sumQuantityForState" => accumulator::output_window(
                accumulator::sum(expression::int_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "SumUseInSetWindowFieldsStage", &pipeline)
}
