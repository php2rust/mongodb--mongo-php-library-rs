//! Upstream: mongodb/mongodb tests/Builder/Query/GeoIntersectsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testIntersectsABigPolygon() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "loc" => query::geo_intersects(query::geometry(
            "Polygon",
            php_array![php_array![
                php_array![-100, 60],
                php_array![-100, 0],
                php_array![-100, -60],
                php_array![100, -60],
                php_array![100, 60],
                php_array![-100, 60],
            ]],
            object(php_array![
                "type" => "name",
                "properties" => object(php_array!["name" => "urn:x-mongodb:crs:strictwinding:EPSG:4326"]),
            ]),
        )?)?,
    ])?])?;
    assert_same_pipeline("query", "GeoIntersectsIntersectsABigPolygon", &pipeline)
}

#[test]
fn testIntersectsAPolygon() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "loc" => query::geo_intersects(query::geometry(
            "Polygon",
            php_array![php_array![
                php_array![0, 0],
                php_array![3, 6],
                php_array![6, 1],
                php_array![0, 0],
            ]],
            Optional::Undefined,
        )?)?,
    ])?])?;
    assert_same_pipeline("query", "GeoIntersectsIntersectsAPolygon", &pipeline)
}
