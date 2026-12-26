//! Upstream: mongodb/mongodb tests/Builder/Expression/ConcatOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "itemDescription" => expression::concat(php_array![
            expression::string_field_path("item")?,
            " - ",
            expression::string_field_path("description")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "ConcatExample", &pipeline)
}
