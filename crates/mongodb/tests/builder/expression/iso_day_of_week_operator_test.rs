//! Upstream: mongodb/mongodb tests/Builder/Expression/IsoDayOfWeekOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "name" => expression::string_field_path("name")?,
        "dayOfWeek" => expression::iso_day_of_week(
            expression::date_field_path("birthday")?,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "IsoDayOfWeekExample", &pipeline)
}
