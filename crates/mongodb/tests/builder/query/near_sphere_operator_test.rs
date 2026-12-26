//! Upstream: mongodb/mongodb tests/Builder/Query/NearSphereOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSpecifyCenterPointUsingGeoJSON() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "location" => query::near_sphere(
            query::geometry("Point", php_array![-73.9667, 40.78], Optional::Undefined)?,
            5000,
            1000,
        )?,
    ])?])?;
    assert_same_pipeline(
        "query",
        "NearSphereSpecifyCenterPointUsingGeoJSON",
        &pipeline,
    )
}
