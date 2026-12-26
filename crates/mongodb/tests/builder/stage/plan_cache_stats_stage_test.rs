//! Upstream: mongodb/mongodb tests/Builder/Stage/PlanCacheStatsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testFindCacheEntryDetailsForAQueryHash() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::plan_cache_stats()?,
        stage::r#match(php_array!["planCacheKey" => "B1435201"])?,
    ])?;
    assert_same_pipeline(
        "stage",
        "PlanCacheStatsFindCacheEntryDetailsForAQueryHash",
        &pipeline,
    )
}

#[test]
fn testReturnInformationForAllEntriesInTheQueryCache() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::plan_cache_stats()?])?;
    assert_same_pipeline(
        "stage",
        "PlanCacheStatsReturnInformationForAllEntriesInTheQueryCache",
        &pipeline,
    )
}
