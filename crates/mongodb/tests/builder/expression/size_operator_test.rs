//! Upstream: mongodb/mongodb tests/Builder/Expression/SizeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "numberOfColors" => expression::cond(
            expression::is_array(expression::field_path("colors")?)?,
            expression::size(expression::array_field_path("colors")?)?,
            "NA",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SizeExample", &pipeline)
}
