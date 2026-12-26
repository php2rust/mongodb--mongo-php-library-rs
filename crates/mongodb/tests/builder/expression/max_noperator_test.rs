//! Upstream: mongodb/mongodb tests/Builder/Expression/MaxNOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array![
        "maxScores" => expression::max_n(expression::array_field_path("score")?, 2)?,
    ])?])?;
    assert_same_pipeline("expression", "MaxNExample", &pipeline)
}
