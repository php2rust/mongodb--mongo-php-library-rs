//! Upstream: mongodb/mongodb tests/Builder/Query/TextOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testCaseAndDiacriticInsensitiveSearch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::text(
        "сы́рники CAFÉS",
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?])?;
    assert_same_pipeline("query", "TextCaseAndDiacriticInsensitiveSearch", &pipeline)
}

#[test]
fn testDiacriticSensitiveSearch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::text(
        "CAFÉ",
        Optional::Undefined,
        Optional::Undefined,
        true
    )?])?])?;
    assert_same_pipeline("query", "TextDiacriticSensitiveSearch", &pipeline)
}

#[test]
fn testMatchAnyOfTheSearchTerms() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::text(
        "bake coffee cake",
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?])?;
    assert_same_pipeline("query", "TextMatchAnyOfTheSearchTerms", &pipeline)
}

#[test]
fn testPerformCaseSensitiveSearch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::text(
            "Coffee",
            Optional::Undefined,
            true,
            Optional::Undefined
        )?])?,
        stage::r#match(php_array![query::text(
            r#"\"Café Con Leche\""#,
            Optional::Undefined,
            true,
            Optional::Undefined,
        )?])?,
    ])?;
    assert_same_pipeline("query", "TextPerformCaseSensitiveSearch", &pipeline)
}

#[test]
fn testSearchADifferentLanguage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::text(
        "leche",
        "es",
        Optional::Undefined,
        Optional::Undefined
    )?])?])?;
    assert_same_pipeline("query", "TextSearchADifferentLanguage", &pipeline)
}

#[test]
fn testSearchForASingleWord() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::text(
        "coffee",
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined
    )?])?])?;
    assert_same_pipeline("query", "TextSearchForASingleWord", &pipeline)
}

#[test]
fn testTextSearchScoreExamples() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::text(
            "CAFÉ",
            Optional::Undefined,
            Optional::Undefined,
            true
        )?])?,
        stage::project(php_array!["score" => expression::meta("textScore")?])?,
        stage::sort(php_array!["score" => Sort::TextScore])?,
        stage::limit(5)?,
    ])?;
    assert_same_pipeline("query", "TextTextSearchScoreExamples", &pipeline)
}
