//! Upstream: mongodb/mongodb tests/Builder/Stage/GeoNearStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testDistanceAsAConstantExpression() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::geo_near(
        object(php_array!["type" => "Point", "coordinates" => php_array![-73.99279, 40.719_296]]),
        "dist.calculated",
        Optional::Undefined,
        "dist.location",
        Optional::Undefined,
        expression::add(php_array![1, 1])?,
        expression::add(php_array![0, 1])?,
        query::query(php_array!["category" => "Parks"])?,
        true,
    )?])?;
    assert_same_pipeline("stage", "GeoNearDistanceAsAConstantExpression", &pipeline)
}

#[test]
fn testMaximumDistance() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::geo_near(
        object(php_array!["type" => "Point", "coordinates" => php_array![-73.99279, 40.719_296]]),
        "dist.calculated",
        Optional::Undefined,
        "dist.location",
        Optional::Undefined,
        2,
        Optional::Undefined,
        query::query(php_array!["category" => "Parks"])?,
        true,
    )?])?;
    assert_same_pipeline("stage", "GeoNearMaximumDistance", &pipeline)
}

#[test]
fn testMinimumDistance() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::geo_near(
        object(php_array!["type" => "Point", "coordinates" => php_array![-73.99279, 40.719_296]]),
        "dist.calculated",
        Optional::Undefined,
        "dist.location",
        Optional::Undefined,
        Optional::Undefined,
        2,
        query::query(php_array!["category" => "Parks"])?,
        true,
    )?])?;
    assert_same_pipeline("stage", "GeoNearMinimumDistance", &pipeline)
}

#[test]
fn testSpecifyWhichGeospatialIndexToUse() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::geo_near(
            object(php_array![
                "type" => "Point",
                "coordinates" => php_array![-73.98142, 40.71782],
            ]),
            "dist.calculated",
            Optional::Undefined,
            Optional::Undefined,
            "location",
            Optional::Undefined,
            Optional::Undefined,
            query::query(php_array!["category" => "Parks"])?,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
    ])?;
    assert_same_pipeline(
        "stage",
        "GeoNearSpecifyWhichGeospatialIndexToUse",
        &pipeline,
    )
}

#[test]
fn testWithBoundLetOption() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::lookup(
            "joinedField",
            "places",
            Optional::Undefined,
            Optional::Undefined,
            object(php_array!["pt" => expression::string_field_path("location")?]),
            Pipeline::new(&php_array![stage::geo_near(
                expression::variable("pt")?,
                "distance",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?])?,
        )?,
        stage::r#match(php_array!["name" => "Sara D. Roosevelt Park"])?,
    ])?;
    assert_same_pipeline("stage", "GeoNearWithBoundLetOption", &pipeline)
}

#[test]
fn testWithTheLetOption() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::geo_near(
        expression::variable("pt")?,
        "distance",
        Optional::Undefined,
        "dist.location",
        Optional::Undefined,
        2,
        Optional::Undefined,
        query::query(php_array!["category" => "Parks"])?,
        true,
    )?])?;
    assert_same_pipeline("stage", "GeoNearWithTheLetOption", &pipeline)
}
