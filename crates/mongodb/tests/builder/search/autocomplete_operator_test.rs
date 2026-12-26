//! Upstream: mongodb/mongodb tests/Builder/Search/AutocompleteOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testAcrossMultipleFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                Optional::Undefined,
                Optional::Undefined,
                php_array![
                    search::autocomplete(
                        "title",
                        "inter",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?,
                    search::autocomplete(
                        "plot",
                        "inter",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?,
                ],
                Optional::Undefined,
                1,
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
        stage::project(php_array!["_id" => 0, "title" => 1, "plot" => 1])?,
    ])?;
    assert_same_pipeline("search", "AutocompleteAcrossMultipleFields", &pipeline)
}

#[test]
fn testBasic() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::autocomplete(
                "title",
                "off",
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
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "AutocompleteBasic", &pipeline)
}

#[test]
fn testFuzzy() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::autocomplete(
                "title",
                "pre",
                Optional::Undefined,
                object(php_array!["maxEdits" => 1, "prefixLength" => 1, "maxExpansions" => 256]),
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
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "AutocompleteFuzzy", &pipeline)
}

#[test]
fn testHighlighting() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::autocomplete(
                "title",
                "ger",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            object(php_array!["path" => "title"]),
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
            "score" => php_array!["$meta" => "searchScore"],
            "_id" => 0,
            "title" => 1,
            "highlights" => php_array!["$meta" => "searchHighlights"],
        ])?,
    ])?;
    assert_same_pipeline("search", "AutocompleteHighlighting", &pipeline)
}

#[test]
fn testTokenOrderAny() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::autocomplete(
                "title",
                "men with",
                "any",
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
        stage::limit(4)?,
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "AutocompleteTokenOrderAny", &pipeline)
}

#[test]
fn testTokenOrderSequential() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::autocomplete(
                "title",
                "men with",
                "sequential",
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
        stage::limit(4)?,
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "AutocompleteTokenOrderSequential", &pipeline)
}
