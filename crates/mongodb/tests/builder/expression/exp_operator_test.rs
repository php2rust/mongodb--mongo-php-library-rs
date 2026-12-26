//! Upstream: mongodb/mongodb tests/Builder/Expression/ExpOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "effectiveRate" => expression::subtract(
            expression::exp(expression::number_field_path("interestRate")?)?,
            1,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ExpExample", &pipeline)
}
