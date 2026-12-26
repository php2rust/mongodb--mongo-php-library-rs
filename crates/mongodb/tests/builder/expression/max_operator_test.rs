//! Upstream: mongodb/mongodb tests/Builder/Expression/MaxOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseInProjectStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "quizMax" => expression::max(php_array![expression::number_field_path("quizzes")?])?,
        "labMax" => expression::max(php_array![expression::number_field_path("labs")?])?,
        "examMax" => expression::max(php_array![
            expression::number_field_path("final")?,
            expression::number_field_path("midterm")?,
        ])?,
    ])?])?;
    assert_same_pipeline("expression", "MaxUseInProjectStage", &pipeline)
}
