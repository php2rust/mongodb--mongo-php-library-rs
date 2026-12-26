//! Upstream: mongodb/mongodb tests/Builder/Search/RangeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object_id, utc_date_time};

#[test]
fn testDate() -> Result<(), Thrown> {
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
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
        stage::project(php_array!["_id" => 0, "title" => 1, "released" => 1])?,
    ])?;
    assert_same_pipeline("search", "RangeDate", &pipeline)
}

#[test]
fn testNumberGteLte() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::range(
                "runtime",
                Optional::Undefined,
                2,
                Optional::Undefined,
                3,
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
        stage::project(php_array!["_id" => 0, "title" => 1, "runtime" => 1])?,
    ])?;
    assert_same_pipeline("search", "RangeNumberGteLte", &pipeline)
}

#[test]
fn testNumberLte() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::range(
                "runtime",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                2,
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
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "runtime" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "RangeNumberLte", &pipeline)
}

#[test]
fn testObjectId() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::range(
                "_id",
                Optional::Undefined,
                object_id("573a1396f29313caabce4a9a"),
                Optional::Undefined,
                object_id("573a1396f29313caabce4ae7"),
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
        stage::project(php_array!["_id" => 1, "title" => 1, "released" => 1])?,
    ])?;
    assert_same_pipeline("search", "RangeObjectId", &pipeline)
}

#[test]
fn testString() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::range(
                "title",
                "city",
                Optional::Undefined,
                "country",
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
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "RangeString", &pipeline)
}
