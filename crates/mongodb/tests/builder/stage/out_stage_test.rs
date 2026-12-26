//! Upstream: mongodb/mongodb tests/Builder/Stage/OutStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testOutputToADifferentDatabase() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            expression::string_field_path("author")?,
            php_array![
                "books" => accumulator::push(expression::string_field_path("title")?)?,
            ],
        )?,
        stage::out("authors", "reporting", Optional::Undefined)?,
    ])?;
    assert_same_pipeline("stage", "OutOutputToADifferentDatabase", &pipeline)
}

#[test]
fn testOutputToATimeSeriesCollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::out(
        "sensorData",
        "reporting",
        php_array![
            "timeField" => "timestamp",
            "metaField" => "sensorId",
            "granularity" => "hours",
        ],
    )?])?;
    assert_same_pipeline("stage", "OutOutputToATimeSeriesCollection", &pipeline)
}

#[test]
fn testOutputToSameDatabase() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            expression::string_field_path("author")?,
            php_array![
                "books" => accumulator::push(expression::string_field_path("title")?)?,
            ],
        )?,
        stage::out("authors", Optional::Undefined, Optional::Undefined)?,
    ])?;
    assert_same_pipeline("stage", "OutOutputToSameDatabase", &pipeline)
}
