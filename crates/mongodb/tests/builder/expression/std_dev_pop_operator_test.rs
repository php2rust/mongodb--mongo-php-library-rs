//! Upstream: mongodb/mongodb tests/Builder/Expression/StdDevPopOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseInProjectStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "stdDev" => expression::std_dev_pop(php_array![expression::number_field_path("scores.score")?])?,
    ])?])?;
    assert_same_pipeline("expression", "StdDevPopUseInProjectStage", &pipeline)
}
