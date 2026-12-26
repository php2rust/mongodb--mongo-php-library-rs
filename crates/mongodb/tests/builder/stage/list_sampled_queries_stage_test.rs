//! Upstream: mongodb/mongodb tests/Builder/Stage/ListSampledQueriesStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testListSampledQueriesForASpecificCollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_sampled_queries("social.post")?])?;
    assert_same_pipeline(
        "stage",
        "ListSampledQueriesListSampledQueriesForASpecificCollection",
        &pipeline,
    )
}

#[test]
fn testListSampledQueriesForAllCollections() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_sampled_queries(
        Optional::Undefined
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListSampledQueriesListSampledQueriesForAllCollections",
        &pipeline,
    )
}
