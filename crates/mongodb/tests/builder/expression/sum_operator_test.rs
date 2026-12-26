//! Upstream: mongodb/mongodb tests/Builder/Expression/SumOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseInProjectStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "quizTotal" => expression::sum(php_array![expression::int_field_path("quizzes")?])?,
        "labTotal" => expression::sum(php_array![expression::long_field_path("labs")?])?,
        "examTotal" => expression::sum(php_array![
            expression::double_field_path("final")?,
            expression::decimal_field_path("midterm")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "SumUseInProjectStage", &pipeline)
}
