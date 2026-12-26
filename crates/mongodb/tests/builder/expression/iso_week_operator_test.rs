//! Upstream: mongodb/mongodb tests/Builder/Expression/IsoWeekOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "city" => expression::string_field_path("city")?,
        "weekNumber" => expression::iso_week(
            expression::date_field_path("date")?,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "IsoWeekExample", &pipeline)
}
