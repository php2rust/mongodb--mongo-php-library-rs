//! Upstream: mongodb/mongodb tests/Builder/Expression/HashOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testHashAFieldValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "filename" => 1,
        "hash" => expression::hash(expression::string_field_path("filename")?, "sha256")?,
    ])?])?;
    assert_same_pipeline("expression", "HashHashAFieldValue", &pipeline)
}

#[test]
fn testHashALiteralString() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![object(php_array!["val" => "hello"])])?,
        stage::project(php_array![
            "_id" => 0,
            "hash" => expression::hash(expression::string_field_path("val")?, "xxh64")?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "HashHashALiteralString", &pipeline)
}

#[test]
fn testHashBinData() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "hash" => expression::hash(expression::bin_data_field_path("data")?, "sha256")?,
    ])?])?;
    assert_same_pipeline("expression", "HashHashBinData", &pipeline)
}

#[test]
fn testNullOrMissingInput() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![
            object(php_array!["val" => Value::Null]),
            object(php_array![])
        ])?,
        stage::project(php_array![
            "hash" => expression::hash(expression::string_field_path("val")?, "sha256")?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "HashNullOrMissingInput", &pipeline)
}
