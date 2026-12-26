//! Upstream: mongodb/mongodb tests/Builder/Stage/SetStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAddElementToAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["_id" => 1])?,
        stage::set(php_array![
            "homework" => expression::concat_arrays(php_array![expression::array_field_path("homework")?, php_array![7]])?,
        ])?,
    ])?;
    assert_same_pipeline("stage", "SetAddElementToAnArray", &pipeline)
}

#[test]
fn testAddingFieldsToAnEmbeddedDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set(
        php_array!["specs.fuel_type" => "unleaded"]
    )?])?;
    assert_same_pipeline("stage", "SetAddingFieldsToAnEmbeddedDocument", &pipeline)
}

#[test]
fn testCreatingANewFieldWithExistingFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set(php_array![
        "quizAverage" => expression::avg(php_array![expression::number_field_path("quiz")?])?,
    ])?])?;
    assert_same_pipeline("stage", "SetCreatingANewFieldWithExistingFields", &pipeline)
}

#[test]
fn testOverwritingAnExistingField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set(php_array!["cats" => 20])?])?;
    assert_same_pipeline("stage", "SetOverwritingAnExistingField", &pipeline)
}

#[test]
fn testUsingTwoSetStages() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set(php_array![
            "totalHomework" => expression::sum(php_array![expression::array_field_path("homework")?])?,
            "totalQuiz" => expression::sum(php_array![expression::array_field_path("quiz")?])?,
        ])?,
        stage::set(php_array![
            "totalScore" => expression::add(php_array![
                expression::number_field_path("totalHomework")?,
                expression::number_field_path("totalQuiz")?,
                expression::number_field_path("extraCredit")?,
            ])?,
        ])?,
    ])?;
    assert_same_pipeline("stage", "SetUsingTwoSetStages", &pipeline)
}
