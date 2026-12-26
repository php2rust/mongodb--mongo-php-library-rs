//! Upstream: mongodb/mongodb tests/Builder/Expression/SetEqualsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "cakes" => 1,
        "cupcakes" => 1,
        "sameFlavors" => expression::set_equals(php_array![
            expression::array_field_path("cakes")?,
            expression::array_field_path("cupcakes")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "SetEqualsExample", &pipeline)
}
