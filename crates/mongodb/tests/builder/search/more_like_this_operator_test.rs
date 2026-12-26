//! Upstream: mongodb/mongodb tests/Builder/Search/MoreLikeThisOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object, object_id};

#[test]
fn testInputDocumentExcludedInResults() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                php_array![search::more_like_this(
                    object(php_array![
                        "_id" => object_id("573a1396f29313caabce4a9a"),
                        "genres" => php_array!["Crime", "Drama"],
                        "title" => "The Godfather",
                    ]),
                    Optional::Undefined,
                )?],
                php_array![search::equals(
                    "_id",
                    object_id("573a1396f29313caabce4a9a"),
                    Optional::Undefined,
                    Optional::Undefined,
                )?],
                Optional::Undefined,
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
        stage::limit(5)?,
        stage::project(php_array!["_id" => 1, "title" => 1, "released" => 1, "genres" => 1])?,
    ])?;
    assert_same_pipeline(
        "search",
        "MoreLikeThisInputDocumentExcludedInResults",
        &pipeline,
    )
}

#[test]
fn testMultipleAnalyzers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                Optional::Undefined,
                php_array![search::equals(
                    "_id",
                    object_id("573a1394f29313caabcde9ef"),
                    Optional::Undefined,
                    Optional::Undefined,
                )?],
                php_array![search::more_like_this(
                    object(php_array![
                        "_id" => object_id("573a1396f29313caabce4a9a"),
                        "genres" => php_array!["Crime", "Drama"],
                        "title" => "The Godfather",
                    ]),
                    Optional::Undefined,
                )?],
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
        stage::limit(10)?,
        stage::project(php_array!["title" => 1, "genres" => 1, "_id" => 1])?,
    ])?;
    assert_same_pipeline("search", "MoreLikeThisMultipleAnalyzers", &pipeline)
}

#[test]
fn testSingleDocumentWithMultipleFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::more_like_this(
                object(php_array!["title" => "The Godfather", "genres" => "action"]),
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
        stage::project(php_array!["_id" => 0, "title" => 1, "released" => 1, "genres" => 1])?,
    ])?;
    assert_same_pipeline(
        "search",
        "MoreLikeThisSingleDocumentWithMultipleFields",
        &pipeline,
    )
}
