//! Upstream: mongodb/mongodb tests/Builder/Expression/IsNumberOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testConditionallyModifyFieldsUsingIsNumber() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "points" => expression::cond(
                expression::is_number(expression::field_path("grade")?)?,
                expression::field_path("grade")?,
                expression::switch(
                    php_array![
                        expression::case(
                            expression::eq(expression::field_path("grade")?, "A")?,
                            4,
                        )?,
                        expression::case(
                            expression::eq(expression::field_path("grade")?, "B")?,
                            3,
                        )?,
                        expression::case(
                            expression::eq(expression::field_path("grade")?, "C")?,
                            2,
                        )?,
                        expression::case(
                            expression::eq(expression::field_path("grade")?, "D")?,
                            1,
                        )?,
                        expression::case(
                            expression::eq(expression::field_path("grade")?, "F")?,
                            0,
                        )?,
                    ],
                    Optional::Undefined,
                )?,
            )?,
        ])?,
        stage::group(
            expression::field_path("student_id")?,
            php_array!["GPA" => accumulator::avg(expression::field_path("points")?)?],
        )?,
    ])?;
    assert_same_pipeline(
        "expression",
        "IsNumberConditionallyModifyFieldsUsingIsNumber",
        &pipeline,
    )
}

#[test]
fn testUseIsNumberToCheckIfAFieldIsNumeric() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "isNumber" => expression::is_number(expression::field_path("reading")?)?,
        "hasType" => expression::r#type(expression::field_path("reading")?)?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "IsNumberUseIsNumberToCheckIfAFieldIsNumeric",
        &pipeline,
    )
}
