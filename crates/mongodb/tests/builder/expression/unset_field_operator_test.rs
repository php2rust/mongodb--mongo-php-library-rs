//! Upstream: mongodb/mongodb tests/Builder/Expression/UnsetFieldOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testRemoveASubfield() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(expression::set_field(
        "price",
        expression::variable("ROOT")?,
        expression::unset_field("euro", expression::get_field("price", Optional::Undefined)?,)?,
    )?)?])?;
    assert_same_pipeline("expression", "UnsetFieldRemoveASubfield", &pipeline)
}

#[test]
fn testRemoveFieldsThatContainPeriods() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(expression::unset_field(
        "price.usd",
        expression::variable("ROOT")?
    )?)?])?;
    assert_same_pipeline(
        "expression",
        "UnsetFieldRemoveFieldsThatContainPeriods",
        &pipeline,
    )
}

#[test]
fn testRemoveFieldsThatStartWithADollarSign() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(expression::unset_field(
        expression::literal("$price")?,
        expression::variable("ROOT")?,
    )?)?])?;
    assert_same_pipeline(
        "expression",
        "UnsetFieldRemoveFieldsThatStartWithADollarSign",
        &pipeline,
    )
}
