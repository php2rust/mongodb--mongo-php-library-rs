//! Upstream: mongodb/mongodb tests/Builder/Expression/ConvertOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, decimal128};

#[test]
fn testConvertHexadecimalStringToInteger() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "decimalValue" => expression::convert(
            expression::string_field_path("hexString")?,
            "int",
            Optional::Undefined,
            Optional::Undefined,
            16,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "ConvertConvertHexadecimalStringToInteger",
        &pipeline,
    )
}

#[test]
fn testConvertIntegerToBinaryString() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "binaryString" => expression::convert(
            expression::int_field_path("value")?,
            "string",
            Optional::Undefined,
            Optional::Undefined,
            2,
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "ConvertConvertIntegerToBinaryString",
        &pipeline,
    )
}

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "convertedPrice" => expression::convert(
                expression::field_path("price")?,
                "decimal",
                "Error",
                decimal128("0"),
                Optional::Undefined,
            )?,
            "convertedQty" => expression::convert(
                expression::field_path("qty")?,
                "int",
                expression::concat(php_array![
                    "Could not convert ",
                    expression::to_string(expression::field_path("qty")?)?,
                    " to type integer.",
                ])?,
                0,
                Optional::Undefined,
            )?,
        ])?,
        stage::project(php_array![
            "totalPrice" => expression::switch(
                php_array![
                    expression::case(
                        expression::eq(
                            expression::r#type(expression::field_path("convertedPrice")?)?,
                            "string",
                        )?,
                        "NaN",
                    )?,
                    expression::case(
                        expression::eq(
                            expression::r#type(expression::field_path("convertedQty")?)?,
                            "string",
                        )?,
                        "NaN",
                    )?,
                ],
                expression::multiply(php_array![
                    expression::field_path("convertedPrice")?,
                    expression::field_path("convertedQty")?,
                ])?,
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "ConvertExample", &pipeline)
}
