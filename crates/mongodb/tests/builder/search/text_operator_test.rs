//! Upstream: mongodb/mongodb tests/Builder/Search/TextOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testBasic() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "surfer",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextBasic", &pipeline)
}

#[test]
fn testFuzzyDefault() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "naw yark",
                object(php_array![]),
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(10)?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextFuzzyDefault", &pipeline)
}

#[test]
fn testFuzzyMaxExpansions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "naw yark",
                object(php_array!["maxEdits" => 1, "maxExpansions" => 100]),
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(10)?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextFuzzyMaxExpansions", &pipeline)
}

#[test]
fn testFuzzyPrefixLength() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "naw yark",
                object(php_array!["maxEdits" => 1, "prefixLength" => 2]),
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(8)?,
        stage::project(php_array![
            "_id" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextFuzzyPrefixLength", &pipeline)
}

#[test]
fn testMatchAllUsingSynonyms() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "plot",
                "automobile race",
                Optional::Undefined,
                "all",
                "my_synonyms",
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(20)?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextMatchAllUsingSynonyms", &pipeline)
}

#[test]
fn testMatchAnyUsingEquivalentMapping() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "plot",
                "attire",
                Optional::Undefined,
                "any",
                "my_synonyms",
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextMatchAnyUsingEquivalentMapping", &pipeline)
}

#[test]
fn testMatchAnyUsingExplicitMapping() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "plot",
                "boat race",
                Optional::Undefined,
                "any",
                "my_synonyms",
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(10)?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextMatchAnyUsingExplicitMapping", &pipeline)
}

#[test]
fn testWildcardPath() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                php_array!["wildcard" => "*"],
                "surfer",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "TextWildcardPath", &pipeline)
}
