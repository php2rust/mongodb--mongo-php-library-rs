//! Upstream: mongodb/mongodb tests/Builder/Stage/OutStageLegacyTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, error_handler};
use php2rs_ext_mongodb::bson::SERIALIZABLE;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, stage};

use crate::builder::support::{assert_invalid_argument, assert_same_pipeline, object};

/// `assertDeprecated()`: the call gives one deprecation.
fn assert_deprecated<R>(callable: impl FnOnce() -> R) -> R {
    let (result, errors) = error_handler::collect(callable);
    assert_eq!(errors.len(), 1, "Expected exactly one deprecation notice");
    result
}

fn pipeline(coll: Value) -> Result<Value, Thrown> {
    assert_deprecated(|| {
        Pipeline::new(&php_array![
            stage::group(
                expression::string_field_path("author")?,
                php_array!["books" => accumulator::push(expression::string_field_path("title")?)?],
            )?,
            stage::out(coll, Optional::Undefined, Optional::Undefined)?,
        ])
    })
}

#[test]
fn testDeprecatedOutputToSameDatabaseWithObject() -> Result<(), Thrown> {
    let pipeline = pipeline(object(php_array!["coll" => "authors"]))?;
    assert_same_pipeline("stage", "OutOutputToSameDatabase", &pipeline)
}

#[test]
fn testDeprecatedOutputToADifferentDatabaseWithObject() -> Result<(), Thrown> {
    let pipeline = pipeline(object(php_array!["db" => "reporting", "coll" => "authors"]))?;
    assert_same_pipeline("stage", "OutOutputToADifferentDatabase", &pipeline)
}

/// `new class implements Serializable`.
#[derive(Debug)]
struct Output;

impl PhpObject for Output {
    fn class(&self) -> &'static str {
        "MongoDB\\BSON\\Serializable@anonymous"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == SERIALIZABLE
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        (name == "bsonSerialize")
            .then(|| Ok(object(php_array!["db" => "reporting", "coll" => "authors"])))
    }
}

#[test]
fn testDeprecatedOutputToADifferentDatabaseWithSerializable() -> Result<(), Thrown> {
    let pipeline = pipeline(Value::new_object(Output))?;
    assert_same_pipeline("stage", "OutOutputToADifferentDatabase", &pipeline)
}

#[test]
fn testDeprecatedOutputWithArray() -> Result<(), Thrown> {
    let pipeline = pipeline(Value::Array(
        php_array!["coll" => "authors", "db" => "reporting"],
    ))?;
    assert_same_pipeline("stage", "OutOutputToADifferentDatabase", &pipeline)
}

#[test]
fn testDeprecatedOutputThrowsWithExtraArguments() {
    let result = assert_deprecated(|| {
        stage::out(
            object(php_array!["coll" => "authors"]),
            "reporting",
            Optional::Undefined,
        )
    });
    assert_invalid_argument(result, "$db and $timeseries arguments must not be passed");
}

#[test]
fn testDeprecatedOutputThrowsWithMissingCollField() {
    let result = assert_deprecated(|| {
        stage::out(
            object(php_array!["db" => "reporting"]),
            Optional::Undefined,
            Optional::Undefined,
        )
    });
    assert_invalid_argument(result, "\"coll\" string field");
}
