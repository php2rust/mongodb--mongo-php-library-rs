//! Upstream: mongodb/mongodb tests/Builder/Expression/PowOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "variance" => expression::pow(
            expression::std_dev_pop(php_array![expression::int_field_path("scores.score")?])?,
            2,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "PowExample", &pipeline)
}
