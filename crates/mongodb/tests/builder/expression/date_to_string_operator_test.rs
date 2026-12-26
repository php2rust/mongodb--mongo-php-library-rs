//! Upstream: mongodb/mongodb tests/Builder/Expression/DateToStringOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "yearMonthDayUTC" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%Y-%m-%d",
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "timewithOffsetNY" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%H:%M:%S:%L%z",
            "America/New_York",
            Optional::Undefined,
        )?,
        "timewithOffset430" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%H:%M:%S:%L%z",
            "+04:30",
            Optional::Undefined,
        )?,
        "minutesOffsetNY" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%Z",
            "America/New_York",
            Optional::Undefined,
        )?,
        "minutesOffset430" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%Z",
            "+04:30",
            Optional::Undefined,
        )?,
        "abbreviated_month" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%b",
            "+04:30",
            Optional::Undefined,
        )?,
        "full_month" => expression::date_to_string(
            expression::date_field_path("date")?,
            "%B",
            "+04:30",
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DateToStringExample", &pipeline)
}
