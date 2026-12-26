//! Upstream: mongodb/mongodb tests/Builder/Expression/LastNOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "lastScores" => expression::last_n(3, expression::array_field_path("score")?)?,
    ])?])?;
    assert_same_pipeline("expression", "LastNExample", &pipeline)
}

#[test]
fn testUsingLastNAsAnAggregationExpression() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![
            php_array!["array" => php_array![10, 20, 30, 40]]
        ])?,
        stage::project(php_array![
            "lastThreeElements" => expression::last_n(
                3,
                expression::array_field_path("array")?,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "LastNUsingLastNAsAnAggregationExpression",
        &pipeline,
    )
}
