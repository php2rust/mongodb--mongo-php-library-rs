//! Upstream: mongodb/mongodb tests/Builder/Query/CommentOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAttachACommentToAnAggregationExpression() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![
            0 => query::comment("Don't allow negative inputs.")?,
            "x" => query::gt(0)?,
        ])?,
        stage::group(
            expression::r#mod(expression::number_field_path("x")?, 2)?,
            php_array!["total" => accumulator::sum(expression::number_field_path("x")?)?],
        )?,
    ])?;
    assert_same_pipeline(
        "query",
        "CommentAttachACommentToAnAggregationExpression",
        &pipeline,
    )
}
