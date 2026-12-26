//! Upstream: mongodb/mongodb tests/Builder/Stage/ListLocalSessionsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testListAllLocalSessions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_local_sessions(
        Optional::Undefined,
        true
    )?])?;
    assert_same_pipeline("stage", "ListLocalSessionsListAllLocalSessions", &pipeline)
}

#[test]
fn testListAllLocalSessionsForTheCurrentUser() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_local_sessions(
        Optional::Undefined,
        Optional::Undefined
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListLocalSessionsListAllLocalSessionsForTheCurrentUser",
        &pipeline,
    )
}

#[test]
fn testListAllLocalSessionsForTheSpecifiedUsers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_local_sessions(
        php_array![object(php_array!["user" => "myAppReader", "db" => "test"])],
        Optional::Undefined,
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListLocalSessionsListAllLocalSessionsForTheSpecifiedUsers",
        &pipeline,
    )
}
