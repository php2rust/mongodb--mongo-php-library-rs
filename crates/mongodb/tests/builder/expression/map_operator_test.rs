//! Upstream: mongodb/mongodb tests/Builder/Expression/MapOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAddToEachElementOfAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "adjustedGrades" => expression::map(
            expression::array_field_path("quizzes")?,
            php_array!["$add" => php_array!["$$grade", 2]],
            "grade",
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "MapAddToEachElementOfAnArray", &pipeline)
}

#[test]
fn testConvertCelsiusTemperaturesToFahrenheit() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "tempsF" => expression::map(
            expression::array_field_path("tempsC")?,
            expression::add(php_array![
                expression::multiply(php_array![expression::variable("tempInCelsius")?, 1.8])?,
                32,
            ])?,
            "tempInCelsius",
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "MapConvertCelsiusTemperaturesToFahrenheit",
        &pipeline,
    )
}

#[test]
fn testTruncateEachArrayElement() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "city" => expression::string_field_path("city")?,
        "integerValues" => expression::map(
            expression::array_field_path("distances")?,
            expression::trunc(expression::variable("decimalValue")?, Optional::Undefined)?,
            "decimalValue",
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "MapTruncateEachArrayElement", &pipeline)
}

#[test]
fn testUseArrayIndex() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::map(
            expression::array_field_path("scores")?,
            expression::add(php_array![expression::variable("score")?, expression::variable("idx")?])?,
            "score",
            "idx",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "MapUseArrayIndex", &pipeline)
}
