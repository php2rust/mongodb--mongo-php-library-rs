//! Upstream: mongodb/mongodb tests/Builder/Expression/RandOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testGenerateRandomDataPoints() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set(php_array![
            "amount" => expression::multiply(php_array![expression::rand()?, 100])?,
        ])?,
        stage::set(php_array![
            "amount" => expression::floor(expression::number_field_path("amount")?)?,
        ])?,
        stage::merge(
            "donors",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?;
    assert_same_pipeline("expression", "RandGenerateRandomDataPoints", &pipeline)
}

#[test]
fn testSelectRandomItemsFromACollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["district" => 3])?,
        stage::r#match(php_array![query::expr(expression::lt(
            0.5,
            expression::rand()?
        )?)?])?,
        stage::project(php_array!["_id" => 0, "name" => 1, "registered" => 1])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "RandSelectRandomItemsFromACollection",
        &pipeline,
    )
}
