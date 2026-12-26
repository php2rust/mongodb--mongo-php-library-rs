//! Upstream: mongodb/mongodb tests/Builder/Stage/ListSessionsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testListAllSessions() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_sessions(
        Optional::Undefined,
        true
    )?])?;
    assert_same_pipeline("stage", "ListSessionsListAllSessions", &pipeline)
}

#[test]
fn testListAllSessionsForTheCurrentUser() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_sessions(
        Optional::Undefined,
        Optional::Undefined
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListSessionsListAllSessionsForTheCurrentUser",
        &pipeline,
    )
}

#[test]
fn testListAllSessionsForTheSpecifiedUsers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::list_sessions(
        php_array![object(php_array!["user" => "myAppReader", "db" => "test"])],
        Optional::Undefined,
    )?])?;
    assert_same_pipeline(
        "stage",
        "ListSessionsListAllSessionsForTheSpecifiedUsers",
        &pipeline,
    )
}
