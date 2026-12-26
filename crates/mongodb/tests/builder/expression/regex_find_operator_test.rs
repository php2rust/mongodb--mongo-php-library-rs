//! Upstream: mongodb/mongodb tests/Builder/Expression/RegexFindOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testIOption() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "returnObject" => expression::regex_find(
                expression::string_field_path("description")?,
                regex("line", "i"),
                Optional::Undefined,
            )?,
        ])?,
        stage::add_fields(php_array![
            "returnObject" => expression::regex_find(
                expression::string_field_path("description")?,
                "line",
                "i",
            )?,
        ])?,
        stage::add_fields(php_array![
            "returnObject" => expression::regex_find(
                expression::string_field_path("description")?,
                regex("line", ""),
                "i",
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "RegexFindIOption", &pipeline)
}

#[test]
fn testRegexFindAndItsOptions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "returnObject" => expression::regex_find(
            expression::string_field_path("description")?,
            regex("line", ""),
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "RegexFindRegexFindAndItsOptions", &pipeline)
}
