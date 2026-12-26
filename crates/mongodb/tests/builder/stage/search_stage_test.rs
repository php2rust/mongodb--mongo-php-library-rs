//! Upstream: mongodb/mongodb tests/Builder/Stage/SearchStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, expression, query, search, stage, variable,
};

use crate::builder::support::{assert_same_pipeline, object, utc_date_time};

#[test]
fn testCountResults() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::near(
                "released",
                utc_date_time(1_314_835_200_000),
                7_776_000_000,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            object(php_array!["type" => "total"]),
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(
            php_array!["meta" => variable::search_meta(), "title" => 1, "released" => 1]
        )?,
        stage::limit(2)?,
    ])?;
    assert_same_pipeline("stage", "SearchCountResults", &pipeline)
}

#[test]
fn testDateSearchAndSort() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::range(
                "released",
                utc_date_time(1_262_304_000_000),
                Optional::Undefined,
                utc_date_time(1_420_070_400_000),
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
            object(php_array!["released" => -1]),
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
        stage::project(php_array!["_id" => 0, "title" => 1, "released" => 1])?,
    ])?;
    assert_same_pipeline("stage", "SearchDateSearchAndSort", &pipeline)
}

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::near(
                "released",
                utc_date_time(1_314_835_200_000),
                7_776_000_000,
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
        stage::project(php_array!["_id" => 0, "title" => 1, "released" => 1])?,
        stage::limit(5)?,
        stage::facet(php_array![
            "docs" => php_array![],
            "meta" => Pipeline::new(&php_array![
                stage::replace_with(expression::variable("SEARCH_META")?)?,
                stage::limit(1)?,
            ])?,
        ])?,
    ])?;
    assert_same_pipeline("stage", "SearchExample", &pipeline)
}

#[test]
fn testNumberSearchAndSort() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::range(
                "awards.wins",
                3,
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
            php_array!["awards.wins" => -1],
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
        stage::project(php_array!["_id" => 0, "title" => 1, "awards.wins" => 1])?,
    ])?;
    assert_same_pipeline("stage", "SearchNumberSearchAndSort", &pipeline)
}

#[test]
fn testPaginateResultsAfterAToken() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::text(
            "title",
            "war",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        "CMtJGgYQuq+ngwgaCSkAjBYH7AAAAA==",
        Optional::Undefined,
        Optional::Undefined,
        object(php_array!["score" => php_array!["$meta" => "searchScore"], "released" => 1]),
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "SearchPaginateResultsAfterAToken", &pipeline)
}

#[test]
fn testPaginateResultsBeforeAToken() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::text(
            "title",
            "war",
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
        "CJ6kARoGELqvp4MIGgkpACDA3U8BAAA=",
        Optional::Undefined,
        object(php_array!["score" => php_array!["$meta" => "searchScore"], "released" => 1]),
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "SearchPaginateResultsBeforeAToken", &pipeline)
}

#[test]
fn testReturnStoredSourceFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "baseball",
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
            true,
            Optional::Undefined,
        )?,
        stage::r#match(php_array![query::or(php_array![
            query::query(php_array!["imdb.rating" => query::gt(8.2)?])?,
            query::query(php_array!["imdb.votes" => query::gte(4500)?])?,
        ])?])?,
        stage::lookup(
            "document",
            "movies",
            "_id",
            "_id",
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?;
    assert_same_pipeline("stage", "SearchReturnStoredSourceFields", &pipeline)
}

#[test]
fn testSortByScore() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "story",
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
            object(php_array!["score" => php_array!["$meta" => "searchScore", "order" => 1]]),
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "SearchSortByScore", &pipeline)
}

#[test]
fn testTrackSearchTerms() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::text(
                "title",
                "summer",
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
            object(php_array!["searchTerms" => "summer"]),
        )?,
        stage::limit(5)?,
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("stage", "SearchTrackSearchTerms", &pipeline)
}
