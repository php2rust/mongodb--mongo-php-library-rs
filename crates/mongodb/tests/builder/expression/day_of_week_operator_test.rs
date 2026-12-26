//! Upstream: mongodb/mongodb tests/Builder/Expression/DayOfWeekOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "dayOfWeek" => expression::day_of_week(
            expression::date_field_path("date")?,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DayOfWeekExample", &pipeline)
}
