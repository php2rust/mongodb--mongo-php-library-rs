//! Upstream: mongodb/mongodb tests/Builder/Stage/AddFieldsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAddElementToAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["_id" => 1])?,
        stage::add_fields(php_array![
            "homework" => expression::concat_arrays(php_array![expression::array_field_path("homework")?, php_array![7]])?,
        ])?,
    ])?;
    assert_same_pipeline("stage", "AddFieldsAddElementToAnArray", &pipeline)
}

#[test]
fn testAddingFieldsToAnEmbeddedDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(
        php_array!["specs.fuel_type" => "unleaded"]
    )?])?;
    assert_same_pipeline(
        "stage",
        "AddFieldsAddingFieldsToAnEmbeddedDocument",
        &pipeline,
    )
}

#[test]
fn testOverwritingAnExistingField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::add_fields(php_array!["cats" => 20])?])?;
    assert_same_pipeline("stage", "AddFieldsOverwritingAnExistingField", &pipeline)
}

#[test]
fn testUsingTwoAddFieldsStages() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "totalHomework" => expression::sum(php_array![expression::field_path("homework")?])?,
            "totalQuiz" => expression::sum(php_array![expression::field_path("quiz")?])?,
        ])?,
        stage::add_fields(php_array![
            "totalScore" => expression::add(php_array![
                expression::field_path("totalHomework")?,
                expression::field_path("totalQuiz")?,
                expression::field_path("extraCredit")?,
            ])?,
        ])?,
    ])?;
    assert_same_pipeline("stage", "AddFieldsUsingTwoAddFieldsStages", &pipeline)
}
