//! Upstream: mongodb/mongodb tests/Builder/Expression/RegexFindAllOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testIOption() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "returnObject" => expression::regex_find_all(
                expression::string_field_path("description")?,
                regex("line", "i"),
                Optional::Undefined,
            )?,
        ])?,
        stage::add_fields(php_array![
            "returnObject" => expression::regex_find_all(
                expression::string_field_path("description")?,
                "line",
                "i",
            )?,
        ])?,
        stage::add_fields(php_array![
            "returnObject" => expression::regex_find_all(
                expression::string_field_path("description")?,
                regex("line", ""),
                "i",
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "RegexFindAllIOption", &pipeline)
}

#[test]
fn testRegexFindAllAndItsOptions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "returnObject" => expression::regex_find_all(
            expression::string_field_path("description")?,
            regex("line", ""),
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "RegexFindAllRegexFindAllAndItsOptions",
        &pipeline,
    )
}

#[test]
fn testUseCapturedGroupingsToParseUserName() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "names" => expression::regex_find_all(
                expression::string_field_path("comment")?,
                regex("([a-z0-9_.+-]+)@[a-z0-9_.+-]+\\.[a-z0-9_.+-]+", "i"),
                Optional::Undefined,
            )?,
        ])?,
        stage::set(php_array![
            "names" => expression::reduce(
                expression::array_field_path("names.captures")?,
                php_array![],
                expression::concat_arrays(php_array![expression::variable("value")?, expression::variable("this")?])?,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "RegexFindAllUseCapturedGroupingsToParseUserName",
        &pipeline,
    )
}

#[test]
fn testUseRegexFindAllToParseEmailFromString() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "email" => expression::regex_find_all(
                expression::string_field_path("comment")?,
                regex("[a-z0-9_.+-]+@[a-z0-9_.+-]+\\.[a-z0-9_.+-]+", "i"),
                Optional::Undefined,
            )?,
        ])?,
        stage::set(php_array!["email" => expression::string_field_path("email.match")?])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "RegexFindAllUseRegexFindAllToParseEmailFromString",
        &pipeline,
    )
}
