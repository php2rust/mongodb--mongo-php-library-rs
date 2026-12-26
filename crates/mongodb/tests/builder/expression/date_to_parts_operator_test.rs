//! Upstream: mongodb/mongodb tests/Builder/Expression/DateToPartsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "date" => expression::date_to_parts(
            expression::date_field_path("date")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "date_iso" => expression::date_to_parts(
            expression::date_field_path("date")?,
            Optional::Undefined,
            true,
        )?,
        "date_timezone" => expression::date_to_parts(
            expression::date_field_path("date")?,
            "America/New_York",
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DateToPartsExample", &pipeline)
}
