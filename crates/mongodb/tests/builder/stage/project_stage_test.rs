//! Upstream: mongodb/mongodb tests/Builder/Stage/ProjectStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testConditionallyExcludeFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "author.first" => 1,
        "author.last" => 1,
        "author.middle" => expression::cond(
            expression::eq("", expression::string_field_path("author.middle")?)?,
            expression::variable("REMOVE")?,
            expression::string_field_path("author.middle")?,
        )?,
        "title" => 1,
    ])?])?;
    assert_same_pipeline("stage", "ProjectConditionallyExcludeFields", &pipeline)
}

#[test]
fn testExcludeFieldsFromEmbeddedDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::project(php_array!["author.first" => 0, "lastModified" => 0])?,
        stage::project(
            php_array!["author" => object(php_array!["first" => 0]), "lastModified" => 0]
        )?,
    ])?;
    assert_same_pipeline(
        "stage",
        "ProjectExcludeFieldsFromEmbeddedDocuments",
        &pipeline,
    )
}

#[test]
fn testExcludeFieldsFromOutputDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(
        php_array!["lastModified" => 0]
    )?])?;
    assert_same_pipeline(
        "stage",
        "ProjectExcludeFieldsFromOutputDocuments",
        &pipeline,
    )
}

#[test]
fn testIncludeComputedFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "title" => 1,
        "isbn" => object(php_array![
            "prefix" => expression::substr(expression::string_field_path("isbn")?, 0, 3)?,
            "group" => expression::substr(expression::string_field_path("isbn")?, 3, 2)?,
            "publisher" => expression::substr(
                expression::string_field_path("isbn")?,
                5,
                4,
            )?,
            "title" => expression::substr(expression::string_field_path("isbn")?, 9, 3)?,
            "checkDigit" => expression::substr(
                expression::string_field_path("isbn")?,
                12,
                1,
            )?,
        ]),
        "lastName" => expression::string_field_path("author.last")?,
        "copiesSold" => expression::int_field_path("copies")?,
    ])?])?;
    assert_same_pipeline("stage", "ProjectIncludeComputedFields", &pipeline)
}

#[test]
fn testIncludeSpecificFieldsFromEmbeddedDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::project(php_array!["stop.title" => 1])?,
        stage::project(php_array!["stop" => object(php_array!["title" => 1])])?,
    ])?;
    assert_same_pipeline(
        "stage",
        "ProjectIncludeSpecificFieldsFromEmbeddedDocuments",
        &pipeline,
    )
}

#[test]
fn testIncludeSpecificFieldsInOutputDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(
        php_array!["title" => 1, "author" => 1]
    )?])?;
    assert_same_pipeline(
        "stage",
        "ProjectIncludeSpecificFieldsInOutputDocuments",
        &pipeline,
    )
}

#[test]
fn testProjectNewArrayFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "myArray" => php_array![
            expression::field_path("x")?,
            expression::field_path("y")?,
        ],
    ])?])?;
    assert_same_pipeline("stage", "ProjectProjectNewArrayFields", &pipeline)
}

#[test]
fn testSuppressIdFieldInTheOutputDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(
        php_array!["_id" => 0, "title" => 1, "author" => 1]
    )?])?;
    assert_same_pipeline(
        "stage",
        "ProjectSuppressIdFieldInTheOutputDocuments",
        &pipeline,
    )
}
