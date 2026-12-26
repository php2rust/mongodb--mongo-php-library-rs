//! Upstream: mongodb/mongodb tests/Builder/Search/CompoundOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testFilter() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::compound(
            php_array![search::text(
                "description",
                "varieties",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?],
            Optional::Undefined,
            php_array![search::text(
                "description",
                "banana",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?],
            php_array![search::text(
                "description",
                "granny",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?],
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
    )?])?;
    assert_same_pipeline("search", "CompoundFilter", &pipeline)
}

#[test]
fn testMinimumShouldMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::compound(
            php_array![search::text(
                "description",
                "varieties",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?],
            Optional::Undefined,
            php_array![
                search::text(
                    "description",
                    "Fuji",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                search::text(
                    "description",
                    "Golden Delicious",
                    Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "CompoundMinimumShouldMatch", &pipeline)
}

#[test]
fn testMustAndMustNot() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::compound(
            php_array![search::text(
                "description",
                "varieties",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?],
            php_array![search::text(
                "description",
                "apples",
                Optional::Undefined,
                Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "CompoundMustAndMustNot", &pipeline)
}

#[test]
fn testMustAndShould() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                php_array![search::text(
                    "description",
                    "varieties",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?],
                Optional::Undefined,
                php_array![search::text(
                    "description",
                    "Fuji",
                    Optional::Undefined,
                    Optional::Undefined,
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
        stage::project(php_array!["score" => php_array!["$meta" => "searchScore"]])?,
    ])?;
    assert_same_pipeline("search", "CompoundMustAndShould", &pipeline)
}

#[test]
fn testNested() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::compound(
            Optional::Undefined,
            Optional::Undefined,
            php_array![
                search::text(
                    "type",
                    "apple",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                search::compound(
                    php_array![
                        search::text(
                            "category",
                            "organic",
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                        search::equals("in_stock", true, Optional::Undefined, Optional::Undefined,)?,
                    ],
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "CompoundNested", &pipeline)
}
