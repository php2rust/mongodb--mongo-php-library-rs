//! Upstream: mongodb/mongodb tests/Builder/Expression/DateDiffOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, TimeUnit, accumulator, expression, stage,
};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testElapsedTime() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            Value::Null,
            php_array![
                "averageTime" => accumulator::avg(expression::date_diff(
                    expression::date_field_path("purchased")?,
                    expression::date_field_path("delivered")?,
                    TimeUnit::Day,
                    Optional::Undefined,
                    Optional::Undefined,
                )?)?,
            ],
        )?,
        stage::project(php_array![
            "_id" => 0,
            "numDays" => expression::trunc(
                expression::number_field_path("averageTime")?,
                1,
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "DateDiffElapsedTime", &pipeline)
}

#[test]
fn testResultPrecision() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "Start" => expression::date_field_path("start")?,
        "End" => expression::date_field_path("end")?,
        "years" => expression::date_diff(
            expression::date_field_path("start")?,
            expression::date_field_path("end")?,
            TimeUnit::Year,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "months" => expression::date_diff(
            expression::date_field_path("start")?,
            expression::date_field_path("end")?,
            TimeUnit::Month,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "days" => expression::date_diff(
            expression::date_field_path("start")?,
            expression::date_field_path("end")?,
            TimeUnit::Day,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline("expression", "DateDiffResultPrecision", &pipeline)
}

#[test]
fn testWeeksPerMonth() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "wks_default" => expression::date_diff(
            expression::date_field_path("start")?,
            expression::date_field_path("end")?,
            TimeUnit::Week,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "wks_monday" => expression::date_diff(
            expression::date_field_path("start")?,
            expression::date_field_path("end")?,
            TimeUnit::Week,
            Optional::Undefined,
            "Monday",
        )?,
        "wks_friday" => expression::date_diff(
            expression::date_field_path("start")?,
            expression::date_field_path("end")?,
            TimeUnit::Week,
            Optional::Undefined,
            "fri",
        )?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline("expression", "DateDiffWeeksPerMonth", &pipeline)
}
