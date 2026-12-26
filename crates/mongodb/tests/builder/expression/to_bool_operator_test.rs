//! Upstream: mongodb/mongodb tests/Builder/Expression/ToBoolOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "convertedShippedFlag" => expression::switch(
                php_array![
                    expression::case(
                        expression::eq(expression::field_path("shipped")?, "false")?,
                        false,
                    )?,
                    expression::case(
                        expression::eq(expression::field_path("shipped")?, "")?,
                        false,
                    )?,
                ],
                expression::to_bool(expression::field_path("shipped")?)?,
            )?,
        ])?,
        stage::r#match(php_array!["convertedShippedFlag" => false])?,
    ])?;
    assert_same_pipeline("expression", "ToBoolExample", &pipeline)
}
