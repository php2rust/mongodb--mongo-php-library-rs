//! Upstream: mongodb/mongodb tests/Builder/Expression/ToIntOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(
        php_array!["convertedQty" => expression::to_int(expression::field_path("qty")?)?]
    )?])?;
    assert_same_pipeline("expression", "ToIntExample", &pipeline)
}
