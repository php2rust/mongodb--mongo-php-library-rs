//! Upstream: mongodb/mongodb tests/Builder/Stage/ReplaceRootStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testWithADocumentNestedInAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::unwind(
            expression::array_field_path("grades")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::r#match(php_array!["grades.grade" => query::gte(90)?])?,
        stage::replace_root(expression::object_field_path("grades")?)?,
    ])?;
    assert_same_pipeline(
        "stage",
        "ReplaceRootWithADocumentNestedInAnArray",
        &pipeline,
    )
}

#[test]
fn testWithANewDocumentCreatedFromROOTAndADefaultDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_root(
        expression::merge_objects(php_array![
            object(
                php_array!["_id" => "", "name" => "", "email" => "", "cell" => "", "home" => ""]
            ),
            expression::variable("ROOT")?,
        ])?
    )?])?;
    assert_same_pipeline(
        "stage",
        "ReplaceRootWithANewDocumentCreatedFromROOTAndADefaultDocument",
        &pipeline,
    )
}

#[test]
fn testWithANewlyCreatedDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_root(object(php_array![
        "full_name" => expression::concat(php_array![
            expression::string_field_path("first_name")?,
            " ",
            expression::string_field_path("last_name")?,
        ])?,
    ]))?])?;
    assert_same_pipeline("stage", "ReplaceRootWithANewlyCreatedDocument", &pipeline)
}

#[test]
fn testWithAnEmbeddedDocumentField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_root(
        expression::merge_objects(php_array![
            object(php_array!["dogs" => 0, "cats" => 0, "birds" => 0, "fish" => 0]),
            expression::object_field_path("pets")?,
        ])?
    )?])?;
    assert_same_pipeline("stage", "ReplaceRootWithAnEmbeddedDocumentField", &pipeline)
}
