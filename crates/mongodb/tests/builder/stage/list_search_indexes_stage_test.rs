//! Upstream: mongodb/mongodb tests/Builder/Stage/ListSearchIndexesStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testReturnASingleSearchIndexById() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_search_indexes(
        "6524096020da840844a4c4a7",
        Optional::Undefined
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListSearchIndexesReturnASingleSearchIndexById",
        &pipeline,
    )
}

#[test]
fn testReturnASingleSearchIndexByName() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_search_indexes(
        Optional::Undefined,
        "synonym-mappings"
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListSearchIndexesReturnASingleSearchIndexByName",
        &pipeline,
    )
}

#[test]
fn testReturnAllSearchIndexes() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_search_indexes(
        Optional::Undefined,
        Optional::Undefined
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListSearchIndexesReturnAllSearchIndexes",
        &pipeline,
    )
}
