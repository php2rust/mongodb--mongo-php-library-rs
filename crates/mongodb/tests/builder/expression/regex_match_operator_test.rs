//! Upstream: mongodb/mongodb tests/Builder/Expression/RegexMatchOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testIOption() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "result" => expression::regex_match(
                expression::string_field_path("description")?,
                regex("line", "i"),
                Optional::Undefined,
            )?,
        ])?,
        stage::add_fields(php_array![
            "result" => expression::regex_match(
                expression::string_field_path("description")?,
                "line",
                "i",
            )?,
        ])?,
        stage::add_fields(php_array![
            "result" => expression::regex_match(
                expression::string_field_path("description")?,
                regex("line", ""),
                "i",
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "RegexMatchIOption", &pipeline)
}

#[test]
fn testRegexMatchAndItsOptions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "result" => expression::regex_match(
            expression::string_field_path("description")?,
            regex("line", ""),
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "RegexMatchRegexMatchAndItsOptions", &pipeline)
}

#[test]
fn testUseRegexMatchToCheckEmailAddress() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "category" => expression::cond(
            expression::regex_match(
                expression::string_field_path("comment")?,
                regex("[a-z0-9_.+-]+@mongodb.com", "i"),
                Optional::Undefined,
            )?,
            "Employee",
            "External",
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "RegexMatchUseRegexMatchToCheckEmailAddress",
        &pipeline,
    )
}
