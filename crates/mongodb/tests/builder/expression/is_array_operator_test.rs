//! Upstream: mongodb/mongodb tests/Builder/Expression/IsArrayOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "items" => expression::cond(
            expression::and(php_array![
                expression::is_array(expression::field_path("instock")?)?,
                expression::is_array(expression::field_path("ordered")?)?,
            ])?,
            expression::concat_arrays(php_array![
                expression::array_field_path("instock")?,
                expression::array_field_path("ordered")?,
            ])?,
            "One or more fields is not an array.",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "IsArrayExample", &pipeline)
}
