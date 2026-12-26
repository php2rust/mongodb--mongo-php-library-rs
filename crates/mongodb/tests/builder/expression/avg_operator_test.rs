//! Upstream: mongodb/mongodb tests/Builder/Expression/AvgOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseInProjectStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "quizAvg" => expression::avg(php_array![expression::number_field_path("quizzes")?])?,
        "labAvg" => expression::avg(php_array![expression::number_field_path("labs")?])?,
        "examAvg" => expression::avg(php_array![
            expression::number_field_path("final")?,
            expression::number_field_path("midterm")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "AvgUseInProjectStage", &pipeline)
}
