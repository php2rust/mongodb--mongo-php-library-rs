//! Upstream: mongodb/mongodb tests/Builder/Expression/DateSubtractOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, TimeUnit, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAdjustForDaylightSavingsTime() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "location" => 1,
        "start" => expression::date_to_string(
            expression::date_field_path("login")?,
            "%Y-%m-%d %H:%M",
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "days" => expression::date_to_string(
            expression::date_subtract(
                expression::date_field_path("login")?,
                TimeUnit::Day,
                1,
                expression::string_field_path("location")?,
            )?,
            "%Y-%m-%d %H:%M",
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "hours" => expression::date_to_string(
            expression::date_subtract(
                expression::date_field_path("login")?,
                TimeUnit::Hour,
                24,
                expression::string_field_path("location")?,
            )?,
            "%Y-%m-%d %H:%M",
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "startTZInfo" => expression::date_to_string(
            expression::date_field_path("login")?,
            "%Y-%m-%d %H:%M",
            expression::string_field_path("location")?,
            Optional::Undefined,
        )?,
        "daysTZInfo" => expression::date_to_string(
            expression::date_subtract(
                expression::date_field_path("login")?,
                TimeUnit::Day,
                1,
                expression::string_field_path("location")?,
            )?,
            "%Y-%m-%d %H:%M",
            expression::string_field_path("location")?,
            Optional::Undefined,
        )?,
        "hoursTZInfo" => expression::date_to_string(
            expression::date_subtract(
                expression::date_field_path("login")?,
                TimeUnit::Hour,
                24,
                expression::string_field_path("location")?,
            )?,
            "%Y-%m-%d %H:%M",
            expression::string_field_path("location")?,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "DateSubtractAdjustForDaylightSavingsTime",
        &pipeline,
    )
}

#[test]
fn testFilterByRelativeDates() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::expr(expression::gt(
            expression::date_field_path("logoutTime")?,
            expression::date_subtract(
                expression::variable("NOW")?,
                TimeUnit::Week,
                1,
                Optional::Undefined,
            )?,
        )?)?])?,
        stage::project(php_array![
            "_id" => 0,
            "custId" => 1,
            "loggedOut" => expression::date_to_string(
                expression::date_field_path("logoutTime")?,
                "%Y-%m-%d",
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "DateSubtractFilterByRelativeDates", &pipeline)
}

#[test]
fn testSubtractAFixedAmount() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::expr(expression::eq(
            expression::month(expression::date_field_path("logout")?, Optional::Undefined,)?,
            1,
        )?)?])?,
        stage::project(php_array![
            "logoutTime" => expression::date_subtract(
                expression::date_field_path("logout")?,
                TimeUnit::Hour,
                3,
                Optional::Undefined,
            )?,
        ])?,
        stage::merge(
            "connectionTime",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?;
    assert_same_pipeline("expression", "DateSubtractSubtractAFixedAmount", &pipeline)
}
