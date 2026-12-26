//! Upstream: mongodb/mongodb tests/Builder/Expression/SerializeEJSONOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testCanonicalExtendedJSONExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["title" => "Inception"])?,
        stage::project(php_array![
            "ejson" => expression::serialize_ejson(
                expression::variable("ROOT")?,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SerializeEJSONCanonicalExtendedJSONExample",
        &pipeline,
    )
}

#[test]
fn testConvertToJSONString() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["title" => "The Godfather"])?,
        stage::project(php_array![
            "title" => 1,
            "jsonString" => expression::to_string(expression::serialize_ejson(
                expression::variable("ROOT")?,
                Optional::Undefined,
                Optional::Undefined,
            )?)?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "SerializeEJSONConvertToJSONString", &pipeline)
}

#[test]
fn testRelaxedExtendedJSONExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["title" => "Inception"])?,
        stage::project(php_array![
            "ejson" => expression::serialize_ejson(
                expression::variable("ROOT")?,
                true,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SerializeEJSONRelaxedExtendedJSONExample",
        &pipeline,
    )
}

#[test]
fn testSerializeSpecificFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["year" => query::gte(2010)?])?,
        stage::project(php_array![
            "title" => 1,
            "metadataEJSON" => expression::serialize_ejson(
                object(php_array![
                    "releaseDate" => expression::date_field_path("released")?,
                    "runtime" => expression::int_field_path("runtime")?,
                    "imdbRating" => expression::double_field_path("imdb.rating")?,
                ]),
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "SerializeEJSONSerializeSpecificFields",
        &pipeline,
    )
}

#[test]
fn testUseOnErrorForErrorHandling() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "title" => 1,
        "ejson" => expression::serialize_ejson(
            expression::string_field_path("customField")?,
            Optional::Undefined,
            object(php_array!["error" => "Serialization failed"]),
        )?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "SerializeEJSONUseOnErrorForErrorHandling",
        &pipeline,
    )
}
