//! Upstream: mongodb/mongodb tests/Builder/Expression/ReduceOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testArrayConcatenation() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "collapsed" => expression::reduce(
            expression::array_field_path("arr")?,
            php_array![],
            expression::concat_arrays(php_array![expression::variable("value")?, expression::variable("this")?])?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ReduceArrayConcatenation", &pipeline)
}

#[test]
fn testComputingAMultipleReductions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "results" => expression::reduce(
            expression::array_field_path("arr")?,
            php_array![],
            object(php_array![
                "collapsed" => expression::concat_arrays(php_array![
                    expression::variable("value.collapsed")?,
                    expression::variable("this")?,
                ])?,
                "firstValues" => expression::concat_arrays(php_array![
                    expression::variable("value.firstValues")?,
                    expression::slice(
                        expression::variable("this")?,
                        1,
                        Optional::Undefined,
                    )?,
                ])?,
            ]),
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "ReduceComputingAMultipleReductions",
        &pipeline,
    )
}

#[test]
fn testDiscountedMerchandise() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "discountedPrice" => expression::reduce(
            expression::array_field_path("discounts")?,
            expression::number_field_path("price")?,
            expression::multiply(php_array![
                expression::variable("value")?,
                expression::subtract(1, expression::variable("this")?)?,
            ])?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ReduceDiscountedMerchandise", &pipeline)
}

#[test]
fn testMultiplication() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            expression::object_id_field_path("experimentId")?,
            php_array![
                "probabilityArr" => accumulator::push(expression::field_path("probability")?)?,
            ],
        )?,
        stage::project(php_array![
            "description" => 1,
            "results" => expression::reduce(
                expression::array_field_path("probabilityArr")?,
                1,
                expression::multiply(php_array![expression::variable("value")?, expression::variable("this")?])?,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "ReduceMultiplication", &pipeline)
}

#[test]
fn testStringConcatenation() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["hobbies" => query::gt(php_array![])?])?,
        stage::project(php_array![
            "name" => 1,
            "bio" => expression::reduce(
                expression::array_field_path("hobbies")?,
                "My hobbies include:",
                expression::concat(php_array![
                    expression::variable("value")?,
                    expression::cond(
                        expression::eq(
                            expression::variable("value")?,
                            "My hobbies include:",
                        )?,
                        " ",
                        ", ",
                    )?,
                    expression::variable("this")?,
                ])?,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "ReduceStringConcatenation", &pipeline)
}

#[test]
fn testUseAsValueAsAndArrayIndexAs() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "name" => 1,
        "text" => expression::reduce(
            expression::array_field_path("hobbies")?,
            "My hobbies include:",
            expression::concat(php_array![
                expression::variable("accumulatedText")?,
                " ",
                expression::to_string(expression::add(php_array![expression::variable("myIndex")?, 1])?)?,
                ") ",
                expression::variable("hobby")?,
            ])?,
            "hobby",
            "accumulatedText",
            "myIndex",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ReduceUseAsValueAsAndArrayIndexAs", &pipeline)
}
