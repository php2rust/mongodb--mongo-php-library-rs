//! Upstream: mongodb/mongodb tests/Builder/Expression/DeserializeEJSONOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testDeserializeExtendedJSONDocument() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["title" => "Inception"])?,
        stage::project(php_array![
            "original" => expression::variable("ROOT")?,
            "serialized" => expression::serialize_ejson(
                expression::variable("ROOT")?,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
        stage::project(php_array![
            "title" => expression::field_path("original.title")?,
            "deserialized" => expression::deserialize_ejson(
                expression::field_path("serialized")?,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "DeserializeEJSONDeserializeExtendedJSONDocument",
        &pipeline,
    )
}

#[test]
fn testDeserializeSpecificFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["title" => "Inception"])?,
        stage::project(php_array![
            "title" => 1,
            "serializedMetadata" => expression::serialize_ejson(
                object(php_array![
                    "releaseDate" => expression::field_path("released")?,
                    "runtime" => expression::field_path("runtime")?,
                    "rating" => expression::field_path("imdb.rating")?,
                ]),
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
        stage::project(php_array![
            "title" => 1,
            "metadata" => expression::deserialize_ejson(
                expression::field_path("serializedMetadata")?,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "DeserializeEJSONDeserializeSpecificFields",
        &pipeline,
    )
}

#[test]
fn testParseJSONStringAndDeserialize() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![object(php_array![
            "jsonData" => r#"{"_id":{"$oid":"507f1f77bcf86cd799439011"},"title":"The Matrix","year":{"$numberInt":"1999"},"rating":{"$numberDouble":"8.7"}}"#,
        ])])?,
        stage::project(php_array![
            "parsed" => expression::convert(
                expression::field_path("jsonData")?,
                "object",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
        stage::project(php_array![
            "movie" => expression::deserialize_ejson(
                expression::field_path("parsed")?,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "DeserializeEJSONParseJSONStringAndDeserialize",
        &pipeline,
    )
}

#[test]
fn testUseOnErrorForErrorHandling() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "result" => expression::deserialize_ejson(
            expression::field_path("ejsonField")?,
            object(php_array!["error" => "Invalid EJSON format"]),
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "DeserializeEJSONUseOnErrorForErrorHandling",
        &pipeline,
    )
}
