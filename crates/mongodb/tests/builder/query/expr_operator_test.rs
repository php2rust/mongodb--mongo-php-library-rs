//! Upstream: mongodb/mongodb tests/Builder/Query/ExprOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testCompareTwoFieldsFromASingleDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::gt(
            expression::field_path("spent")?,
            expression::field_path("budget")?
        )?
    )?])?])?;
    assert_same_pipeline(
        "query",
        "ExprCompareTwoFieldsFromASingleDocument",
        &pipeline,
    )
}

#[test]
fn testUsingExprWithConditionalStatements() -> Result<(), Thrown> {
    let discounted_price = expression::cond(
        expression::gte(expression::field_path("qty")?, 100)?,
        expression::multiply(php_array![expression::number_field_path("price")?, 0.5])?,
        expression::multiply(php_array![expression::number_field_path("price")?, 0.75])?,
    )?;
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::lt(discounted_price.clone(), 5)?
    )?])?])?;
    assert_same_pipeline("query", "ExprUsingExprWithConditionalStatements", &pipeline)
}
