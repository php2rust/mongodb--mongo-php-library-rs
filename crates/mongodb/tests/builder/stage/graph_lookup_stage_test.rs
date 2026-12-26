//! Upstream: mongodb/mongodb tests/Builder/Stage/GraphLookupStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAcrossMultipleCollections() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::graph_lookup(
        "airports",
        expression::string_field_path("nearestAirport")?,
        "connects",
        "airport",
        "destinations",
        2,
        "numConnections",
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "GraphLookupAcrossMultipleCollections", &pipeline)
}

#[test]
fn testWithAQueryFilter() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["name" => "Tanya Jordan"])?,
        stage::graph_lookup(
            "people",
            expression::string_field_path("friends")?,
            "friends",
            "name",
            "golfers",
            Optional::Undefined,
            Optional::Undefined,
            query::query(php_array!["hobbies" => "golf"])?,
        )?,
        stage::project(php_array![
            "connections who play golf" => expression::string_field_path("golfers.name")?,
            "name" => 1,
            "friends" => 1,
        ])?,
    ])?;
    assert_same_pipeline("stage", "GraphLookupWithAQueryFilter", &pipeline)
}

#[test]
fn testWithinASingleCollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::graph_lookup(
        "employees",
        expression::string_field_path("reportsTo")?,
        "reportsTo",
        "name",
        "reportingHierarchy",
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "GraphLookupWithinASingleCollection", &pipeline)
}
