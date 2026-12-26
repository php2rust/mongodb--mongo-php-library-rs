//! Upstream: mongodb/mongodb tests/Builder/Expression/LetOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "finalTotal" => expression::r#let(
            object(php_array![
                "total" => expression::add(php_array![
                    expression::number_field_path("price")?,
                    expression::number_field_path("tax")?,
                ])?,
                "discounted" => expression::cond(
                    expression::bool_field_path("applyDiscount")?,
                    0.9,
                    1,
                )?,
            ]),
            expression::multiply(php_array![
                expression::variable("total")?,
                expression::variable("discounted")?,
            ])?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "LetExample", &pipeline)
}
