//! Upstream: mongodb/mongodb tests/Builder/Expression/DateFromPartsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "date" => expression::date_from_parts(
            2017,
            Optional::Undefined,
            2,
            Optional::Undefined,
            8,
            Optional::Undefined,
            12,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "date_iso" => expression::date_from_parts(
            Optional::Undefined,
            2017,
            Optional::Undefined,
            6,
            Optional::Undefined,
            3,
            12,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        "date_timezone" => expression::date_from_parts(
            2016,
            Optional::Undefined,
            12,
            Optional::Undefined,
            31,
            Optional::Undefined,
            23,
            46,
            12,
            Optional::Undefined,
            "America/New_York",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "DateFromPartsExample", &pipeline)
}
