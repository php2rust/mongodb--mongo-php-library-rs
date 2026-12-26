//! Upstream: mongodb/mongodb tests/Builder/Expression/SetDifferenceOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "flowerFieldA" => 1,
        "flowerFieldB" => 1,
        "inBOnly" => expression::set_difference(
            expression::array_field_path("flowerFieldB")?,
            expression::array_field_path("flowerFieldA")?,
        )?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline("expression", "SetDifferenceExample", &pipeline)
}
