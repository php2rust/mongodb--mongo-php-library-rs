//! Upstream: mongodb/mongodb tests/Builder/Expression/DateFromStringOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, utc_date_time};

#[test]
fn testConvertingDates() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "date" => expression::date_from_string(
            expression::string_field_path("date")?,
            Optional::Undefined,
            "America/New_York",
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DateFromStringConvertingDates", &pipeline)
}

#[test]
fn testOnError() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "date" => expression::date_from_string(
            expression::string_field_path("date")?,
            Optional::Undefined,
            expression::string_field_path("timezone")?,
            expression::string_field_path("date")?,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DateFromStringOnError", &pipeline)
}

#[test]
fn testOnNull() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "date" => expression::date_from_string(
            expression::string_field_path("date")?,
            Optional::Undefined,
            expression::string_field_path("timezone")?,
            Optional::Undefined,
            utc_date_time(0),
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DateFromStringOnNull", &pipeline)
}
