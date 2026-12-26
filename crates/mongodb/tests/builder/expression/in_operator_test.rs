//! Upstream: mongodb/mongodb tests/Builder/Expression/InOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "store location" => expression::field_path("location")?,
        "has bananas" => expression::r#in(
            "bananas",
            expression::array_field_path("in_stock")?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "InExample", &pipeline)
}
