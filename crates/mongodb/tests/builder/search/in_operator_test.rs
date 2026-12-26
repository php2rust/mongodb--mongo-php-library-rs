//! Upstream: mongodb/mongodb tests/Builder/Search/InOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object_id, utc_date_time};

#[test]
fn testArrayValueFieldMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::r#in(
                "accounts",
                php_array![371_138, 371_139, 371_140],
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
        stage::project(php_array!["_id" => 0, "name" => 1, "accounts" => 1])?,
    ])?;
    assert_same_pipeline("search", "InArrayValueFieldMatch", &pipeline)
}

#[test]
fn testCompoundQueryMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                php_array![search::r#in(
                    "name",
                    php_array!["james sanchez", "jennifer lawrence"],
                    Optional::Undefined,
                    Optional::Undefined,
                )?],
                Optional::Undefined,
                php_array![search::r#in(
                    "_id",
                    php_array![
                        object_id("5ca4bbcea2dd94ee58162a72"),
                        object_id("5ca4bbcea2dd94ee58162a91"),
                    ],
                    Optional::Undefined,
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
        stage::limit(5)?,
        stage::project(php_array![
            "_id" => 1,
            "name" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "InCompoundQueryMatch", &pipeline)
}

#[test]
fn testSingleValueFieldMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::r#in(
                "birthdate",
                php_array![
                    utc_date_time(226_117_231_000),
                    utc_date_time(226_022_400_000),
                    utc_date_time(231_803_855_000),
                ],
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
        stage::project(php_array!["_id" => 0, "name" => 1, "birthdate" => 1])?,
    ])?;
    assert_same_pipeline("search", "InSingleValueFieldMatch", &pipeline)
}
