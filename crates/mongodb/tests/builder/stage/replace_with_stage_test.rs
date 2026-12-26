//! Upstream: mongodb/mongodb tests/Builder/Stage/ReplaceWithStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testADocumentNestedInAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::unwind(
            expression::array_field_path("grades")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::r#match(php_array!["grades.grade" => query::gte(90)?])?,
        stage::replace_with(expression::object_field_path("grades")?)?,
    ])?;
    assert_same_pipeline("stage", "ReplaceWithADocumentNestedInAnArray", &pipeline)
}

#[test]
fn testANewDocumentCreatedFromROOTAndADefaultDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(
        expression::merge_objects(php_array![
            object(
                php_array!["_id" => "", "name" => "", "email" => "", "cell" => "", "home" => ""]
            ),
            expression::variable("ROOT")?,
        ])?
    )?])?;
    assert_same_pipeline(
        "stage",
        "ReplaceWithANewDocumentCreatedFromROOTAndADefaultDocument",
        &pipeline,
    )
}

#[test]
fn testANewlyCreatedDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["status" => "C"])?,
        stage::replace_with(object(php_array![
            "_id" => expression::object_field_path("_id")?,
            "item" => expression::field_path("item")?,
            "amount" => expression::multiply(php_array![
                expression::number_field_path("price")?,
                expression::number_field_path("quantity")?,
            ])?,
            "status" => "Complete",
            "asofDate" => expression::variable("NOW")?,
        ]))?,
    ])?;
    assert_same_pipeline("stage", "ReplaceWithANewlyCreatedDocument", &pipeline)
}

#[test]
fn testAnEmbeddedDocumentField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::replace_with(
        expression::merge_objects(php_array![
            object(php_array!["dogs" => 0, "cats" => 0, "birds" => 0, "fish" => 0]),
            expression::object_field_path("pets")?,
        ])?
    )?])?;
    assert_same_pipeline("stage", "ReplaceWithAnEmbeddedDocumentField", &pipeline)
}
