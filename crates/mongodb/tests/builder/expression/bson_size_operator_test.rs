//! Upstream: mongodb/mongodb tests/Builder/Expression/BsonSizeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testReturnCombinedSizeOfAllDocumentsInACollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        Value::Null,
        php_array![
            "combined_object_size" => accumulator::sum(expression::bson_size(expression::variable("ROOT")?)?)?,
        ],
    )?])?;
    assert_same_pipeline(
        "expression",
        "BsonSizeReturnCombinedSizeOfAllDocumentsInACollection",
        &pipeline,
    )
}

#[test]
fn testReturnDocumentWithLargestSpecifiedField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::project(php_array![
            "name" => expression::string_field_path("name")?,
            "task_object_size" => expression::bson_size(expression::object_field_path("current_task")?)?,
        ])?,
        stage::sort(php_array!["task_object_size" => Sort::Desc])?,
        stage::limit(1)?,
    ])?;
    assert_same_pipeline(
        "expression",
        "BsonSizeReturnDocumentWithLargestSpecifiedField",
        &pipeline,
    )
}

#[test]
fn testReturnSizesOfDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => 1,
        "object_size" => expression::bson_size(expression::variable("ROOT")?)?,
    ])?])?;
    assert_same_pipeline("expression", "BsonSizeReturnSizesOfDocuments", &pipeline)
}
