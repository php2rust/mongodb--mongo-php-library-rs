//! Upstream: mongodb/mongodb tests/Builder/Expression/HexHashOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testHashAFieldValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "filename" => 1,
        "hexHash" => expression::hex_hash(
            expression::string_field_path("filename")?,
            "sha256",
        )?,
    ])?])?;
    assert_same_pipeline("expression", "HexHashHashAFieldValue", &pipeline)
}

#[test]
fn testNullOrMissingInput() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![
            object(php_array!["val" => Value::Null]),
            object(php_array![])
        ])?,
        stage::project(php_array![
            "hexHash" => expression::hex_hash(
                expression::string_field_path("val")?,
                "sha256",
            )?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "HexHashNullOrMissingInput", &pipeline)
}
