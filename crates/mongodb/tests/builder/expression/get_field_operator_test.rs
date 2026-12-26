//! Upstream: mongodb/mongodb tests/Builder/Expression/GetFieldOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testQueryAFieldInASubdocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::lte(
            expression::get_field(
                expression::literal("$small")?,
                expression::int_field_path("quantity")?,
            )?,
            20,
        )?
    )?])?])?;
    assert_same_pipeline("expression", "GetFieldQueryAFieldInASubdocument", &pipeline)
}

#[test]
fn testQueryFieldsThatContainPeriods() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::gt(
            expression::get_field("price.usd", Optional::Undefined)?,
            200
        )?
    )?])?])?;
    assert_same_pipeline(
        "expression",
        "GetFieldQueryFieldsThatContainPeriods",
        &pipeline,
    )
}

#[test]
fn testQueryFieldsThatStartWithADollarSign() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::gt(
            expression::get_field(expression::literal("$price")?, Optional::Undefined)?,
            200,
        )?
    )?])?])?;
    assert_same_pipeline(
        "expression",
        "GetFieldQueryFieldsThatStartWithADollarSign",
        &pipeline,
    )
}
