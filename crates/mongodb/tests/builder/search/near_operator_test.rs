//! Upstream: mongodb/mongodb tests/Builder/Search/NearOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object, utc_date_time};

#[test]
fn testCompound() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                search::text(
                    "property_type",
                    "Apartment",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                Optional::Undefined,
                search::near(
                    "address.location",
                    object(php_array![
                        "type" => "Point",
                        "coordinates" => php_array![114.15027, 22.28158],
                    ]),
                    1000,
                    Optional::Undefined,
                )?,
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
        stage::limit(3)?,
        stage::project(php_array![
            "_id" => 0,
            "property_type" => 1,
            "address" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "NearCompound", &pipeline)
}

#[test]
fn testDate() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::near(
                "released",
                utc_date_time(-1_713_657_600_000),
                7_776_000_000,
                Optional::Undefined,
            )?,
            "releaseddate",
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
        stage::limit(3)?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "released" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "NearDate", &pipeline)
}

#[test]
fn testGeoJSONPoint() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::near(
                "address.location",
                object(php_array![
                    "type" => "Point",
                    "coordinates" => php_array![-8.61308, 41.1413],
                ]),
                1000,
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
        stage::limit(3)?,
        stage::project(php_array![
            "_id" => 0,
            "name" => 1,
            "address" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "NearGeoJSONPoint", &pipeline)
}

#[test]
fn testNumber() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::near("runtime", 279, 2, Optional::Undefined)?,
            "runtimes",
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
        stage::limit(7)?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "runtime" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "NearNumber", &pipeline)
}
