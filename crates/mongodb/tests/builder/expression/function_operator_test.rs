//! Upstream: mongodb/mongodb tests/Builder/Expression/FunctionOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAlternativeToWhere() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::function(
            r#"function(name) {
    return hex_md5(name) == "15b0a220baa16331e8d80e15367677ad";
}"#,
            php_array![expression::string_field_path("name")?],
            "js",
        )?
    )?])?])?;
    assert_same_pipeline("expression", "FunctionAlternativeToWhere", &pipeline)
}

#[test]
fn testUsageExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "isFound" => expression::function(
            r#"function(name) {
    return hex_md5(name) == "15b0a220baa16331e8d80e15367677ad"
}"#,
            php_array![expression::string_field_path("name")?],
            "js",
        )?,
        "message" => expression::function(
            r"function(name, scores) {
    let total = Array.sum(scores);
    return `Hello ${name}. Your total score is ${total}.`
}",
            php_array![
                expression::string_field_path("name")?,
                expression::string_field_path("scores")?,
            ],
            "js",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "FunctionUsageExample", &pipeline)
}
