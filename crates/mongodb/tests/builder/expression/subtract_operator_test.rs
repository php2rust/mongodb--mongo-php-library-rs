//! Upstream: mongodb/mongodb tests/Builder/Expression/SubtractOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSubtractMillisecondsFromADate() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "dateDifference" => expression::subtract(
            expression::date_field_path("date")?,
            5 * 60 * 1000,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "SubtractSubtractMillisecondsFromADate",
        &pipeline,
    )
}

#[test]
fn testSubtractNumbers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "total" => expression::subtract(
            expression::add(php_array![
                expression::number_field_path("price")?,
                expression::number_field_path("fee")?,
            ])?,
            expression::number_field_path("discount")?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SubtractSubtractNumbers", &pipeline)
}

#[test]
fn testSubtractTwoDates() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "dateDifference" => expression::subtract(
            expression::variable("NOW")?,
            expression::date_field_path("date")?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SubtractSubtractTwoDates", &pipeline)
}
