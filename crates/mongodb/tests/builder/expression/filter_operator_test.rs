//! Upstream: mongodb/mongodb tests/Builder/Expression/FilterOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "items" => expression::filter(
            expression::array_field_path("items")?,
            expression::gte(expression::variable("item.price")?, 100)?,
            "item",
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "FilterExample", &pipeline)
}

#[test]
fn testLimitGreaterThanPossibleMatches() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "items" => expression::filter(
            expression::array_field_path("items")?,
            expression::gte(expression::variable("item.price")?, 100)?,
            "item",
            Optional::Undefined,
            5,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "FilterLimitGreaterThanPossibleMatches",
        &pipeline,
    )
}

#[test]
fn testUseTheArrayIndexAsField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "name" => 1,
        "secondaryHobbies" => expression::filter(
            expression::array_field_path("hobbies")?,
            expression::eq(expression::r#mod(expression::variable("myIndex")?, 2)?, 0)?,
            Optional::Undefined,
            "myIndex",
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "FilterUseTheArrayIndexAsField", &pipeline)
}

#[test]
fn testUsingTheLimitField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "items" => expression::filter(
            expression::array_field_path("items")?,
            expression::gte(expression::variable("item.price")?, 100)?,
            "item",
            Optional::Undefined,
            1,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "FilterUsingTheLimitField", &pipeline)
}
