//! Upstream: mongodb/mongodb tests/Builder/Search/GeoWithinOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testBox() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::geo_within(
                "address.location",
                object(php_array![
                    "bottomLeft" => object(php_array![
                        "type" => "Point",
                        "coordinates" => php_array![112.467, -55.05],
                    ]),
                    "topRight" => object(php_array![
                        "type" => "Point",
                        "coordinates" => php_array![168, -9.133],
                    ]),
                ]),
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
        stage::limit(3)?,
        stage::project(php_array!["_id" => 0, "name" => 1, "address" => 1])?,
    ])?;
    assert_same_pipeline("search", "GeoWithinBox", &pipeline)
}

#[test]
fn testCircle() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::geo_within(
                "address.location",
                Optional::Undefined,
                object(php_array![
                    "center" => object(php_array![
                        "type" => "Point",
                        "coordinates" => php_array![-73.54, 45.54],
                    ]),
                    "radius" => 1600,
                ]),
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
        stage::limit(3)?,
        stage::project(php_array!["_id" => 0, "name" => 1, "address" => 1])?,
    ])?;
    assert_same_pipeline("search", "GeoWithinCircle", &pipeline)
}

#[test]
fn testGeometry() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::geo_within(
                "address.location",
                Optional::Undefined,
                Optional::Undefined,
                object(php_array![
                    "type" => "Polygon",
                    "coordinates" => php_array![php_array![
                        php_array![-161.323_242, 22.512_557],
                        php_array![-152.446_289, 22.065_278],
                        php_array![-156.09375, 17.811_456],
                        php_array![-161.323_242, 22.512_557],
                    ]],
                ]),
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
        stage::limit(3)?,
        stage::project(php_array!["_id" => 0, "name" => 1, "address" => 1])?,
    ])?;
    assert_same_pipeline("search", "GeoWithinGeometry", &pipeline)
}
