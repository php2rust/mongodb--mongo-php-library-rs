//! Upstream: mongodb/mongodb tests/Builder/Expression/SetFieldOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAddFieldsThatContainPeriods() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::replace_with(expression::set_field(
            "price.usd",
            expression::variable("ROOT")?,
            expression::field_path("price")?,
        )?)?,
        stage::unset(php_array!["price"])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SetFieldAddFieldsThatContainPeriods",
        &pipeline,
    )
}

#[test]
fn testAddFieldsThatStartWithADollarSign() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::replace_with(expression::set_field(
            expression::literal("$price")?,
            expression::variable("ROOT")?,
            expression::field_path("price")?,
        )?)?,
        stage::unset(php_array!["price"])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SetFieldAddFieldsThatStartWithADollarSign",
        &pipeline,
    )
}

#[test]
fn testRemoveFieldsThatContainPeriods() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(expression::set_field(
        "price.usd",
        expression::variable("ROOT")?,
        expression::variable("REMOVE")?,
    )?)?])?;
    assert_same_pipeline(
        "expression",
        "SetFieldRemoveFieldsThatContainPeriods",
        &pipeline,
    )
}

#[test]
fn testRemoveFieldsThatStartWithADollarSign() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(expression::set_field(
        expression::literal("$price")?,
        expression::variable("ROOT")?,
        expression::variable("REMOVE")?,
    )?)?])?;
    assert_same_pipeline(
        "expression",
        "SetFieldRemoveFieldsThatStartWithADollarSign",
        &pipeline,
    )
}

#[test]
fn testUpdateFieldsThatContainPeriods() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["_id" => 1])?,
        stage::replace_with(expression::set_field(
            "price.usd",
            expression::variable("ROOT")?,
            49.99
        )?)?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SetFieldUpdateFieldsThatContainPeriods",
        &pipeline,
    )
}

#[test]
fn testUpdateFieldsThatStartWithADollarSign() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["_id" => 1])?,
        stage::replace_with(expression::set_field(
            expression::literal("$price")?,
            expression::variable("ROOT")?,
            49.99,
        )?)?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SetFieldUpdateFieldsThatStartWithADollarSign",
        &pipeline,
    )
}
