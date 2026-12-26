//! Upstream: mongodb/mongodb tests/Builder/Query/EqOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testEqualsASpecifiedValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["qty" => query::eq(20)?]
    )?])?;
    assert_same_pipeline("query", "EqEqualsASpecifiedValue", &pipeline)
}

#[test]
fn testEqualsAnArrayValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["tags" => query::eq(php_array!["A", "B"])?]
    )?])?;
    assert_same_pipeline("query", "EqEqualsAnArrayValue", &pipeline)
}

#[test]
fn testFieldInEmbeddedDocumentEqualsAValue() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["item.name" => query::eq("ab")?]
    )?])?;
    assert_same_pipeline("query", "EqFieldInEmbeddedDocumentEqualsAValue", &pipeline)
}

#[test]
fn testRegexMatchBehaviour() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["company" => "MongoDB"])?,
        stage::r#match(php_array!["company" => query::eq("MongoDB")?])?,
        stage::r#match(php_array!["company" => regex("^MongoDB", "")])?,
        stage::r#match(php_array!["company" => query::eq(regex("^MongoDB", ""))?])?,
    ])?;
    assert_same_pipeline("query", "EqRegexMatchBehaviour", &pipeline)
}
