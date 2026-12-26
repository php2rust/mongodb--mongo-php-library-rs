//! Upstream: mongodb/mongodb tests/Builder/Accumulator/MaxAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseInGroupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("item")?,
        php_array![
            "maxTotalAmount" => accumulator::max(expression::multiply(php_array![
                expression::number_field_path("price")?,
                expression::int_field_path("quantity")?,
            ])?)?,
            "maxQuantity" => accumulator::max(expression::int_field_path("quantity")?)?,
        ],
    )?])?;
    assert_same_pipeline("accumulator", "MaxUseInGroupStage", &pipeline)
}

#[test]
fn testUseInSetWindowFieldsStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "maximumQuantityForState" => accumulator::output_window(
                accumulator::max(expression::int_field_path("quantity")?)?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "MaxUseInSetWindowFieldsStage", &pipeline)
}
