//! Upstream: mongodb/mongodb tests/Builder/Expression/ToObjectIdOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "convertedId" => expression::to_object_id(expression::field_path("_id")?)?,
        ])?,
        stage::sort(php_array!["convertedId" => Sort::Desc])?,
    ])?;
    assert_same_pipeline("expression", "ToObjectIdExample", &pipeline)
}
