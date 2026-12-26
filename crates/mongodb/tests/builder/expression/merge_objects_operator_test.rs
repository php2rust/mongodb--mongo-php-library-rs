//! Upstream: mongodb/mongodb tests/Builder/Expression/MergeObjectsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testMergeObjects() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::lookup(
            "fromItems",
            "items",
            "item",
            "item",
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::replace_root(expression::merge_objects(php_array![
            expression::array_elem_at(expression::array_field_path("fromItems")?, 0)?,
            expression::variable("ROOT")?,
        ])?)?,
        stage::project(php_array!["fromItems" => 0])?,
    ])?;
    assert_same_pipeline("expression", "MergeObjectsMergeObjects", &pipeline)
}
