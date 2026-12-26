//! Upstream: mongodb/mongodb tests/Builder/Expression/SwitchOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => 1,
        "summary" => expression::switch(
            php_array![
                expression::case(
                    expression::gte(
                        expression::avg(php_array![expression::int_field_path("scores")?])?,
                        90,
                    )?,
                    "Doing great!",
                )?,
                expression::case(
                    expression::and(php_array![
                        expression::gte(
                            expression::avg(php_array![expression::int_field_path("scores")?])?,
                            80,
                        )?,
                        expression::lt(
                            expression::avg(php_array![expression::int_field_path("scores")?])?,
                            90,
                        )?,
                    ])?,
                    "Doing pretty well.",
                )?,
                expression::case(
                    expression::lt(
                        expression::avg(php_array![expression::int_field_path("scores")?])?,
                        80,
                    )?,
                    "Needs improvement.",
                )?,
            ],
            "No scores found.",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SwitchExample", &pipeline)
}
