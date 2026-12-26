//! Upstream: mongodb/mongodb tests/Builder/Query/ElemMatchOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testArrayOfEmbeddedDocuments() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "results" => query::elem_match(query::query(php_array!["product" => "xyz", "score" => query::gte(8)?])?)?,
    ])?])?;
    assert_same_pipeline("query", "ElemMatchArrayOfEmbeddedDocuments", &pipeline)
}

#[test]
fn testElementMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "results" => query::elem_match(query::field_query(php_array![query::gte(80)?, query::lt(85)?])?)?,
    ])?])?;
    assert_same_pipeline("query", "ElemMatchElementMatch", &pipeline)
}

#[test]
fn testSingleFieldOperator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["results" => query::elem_match(query::gt(10)?)?]
    )?])?;
    assert_same_pipeline("query", "ElemMatchSingleFieldOperator", &pipeline)
}

#[test]
fn testSingleQueryCondition() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "results" => query::elem_match(query::query(php_array!["product" => query::ne("xyz")?])?)?,
    ])?])?;
    assert_same_pipeline("query", "ElemMatchSingleQueryCondition", &pipeline)
}

#[test]
fn testUsingOrWithElemMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "game" => query::elem_match(query::or(php_array![
            query::query(php_array!["score" => query::gt(10)?])?,
            query::query(php_array!["score" => query::lt(5)?])?,
        ])?)?,
    ])?])?;
    assert_same_pipeline("query", "ElemMatchUsingOrWithElemMatch", &pipeline)
}
