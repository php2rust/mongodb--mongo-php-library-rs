//! Upstream: mongodb/mongodb tests/Builder/Search/GeoShapeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testDisjoint() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::geo_shape(
                "address.location",
                "disjoint",
                object(php_array![
                    "type" => "Polygon",
                    "coordinates" => php_array![php_array![
                        php_array![-161.323242, 22.512557],
                        php_array![-152.446289, 22.065278],
                        php_array![-156.09375, 17.811456],
                        php_array![-161.323242, 22.512557],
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
        stage::project(php_array![
            "_id" => 0,
            "name" => 1,
            "address" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "GeoShapeDisjoint", &pipeline)
}

#[test]
fn testIntersect() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::geo_shape(
                "address.location",
                "intersects",
                object(php_array![
                    "type" => "MultiPolygon",
                    "coordinates" => php_array![
                        php_array![php_array![
                            php_array![2.16942, 41.40082],
                            php_array![2.17963, 41.40087],
                            php_array![2.18146, 41.39716],
                            php_array![2.15533, 41.40686],
                            php_array![2.14596, 41.38475],
                            php_array![2.17519, 41.41035],
                            php_array![2.16942, 41.40082],
                        ]],
                        php_array![php_array![
                            php_array![2.16365, 41.39416],
                            php_array![2.16963, 41.39726],
                            php_array![2.15395, 41.38005],
                            php_array![2.17935, 41.43038],
                            php_array![2.16365, 41.39416],
                        ]],
                    ],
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
        stage::project(php_array![
            "_id" => 0,
            "name" => 1,
            "address" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "GeoShapeIntersect", &pipeline)
}

#[test]
fn testWithin() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::geo_shape(
                "address.location",
                "within",
                object(php_array![
                    "type" => "Polygon",
                    "coordinates" => php_array![php_array![
                        php_array![-74.3994140625, 40.5305017757],
                        php_array![-74.7290039063, 40.5805846641],
                        php_array![-74.7729492188, 40.9467136651],
                        php_array![-74.0698242188, 41.1290213475],
                        php_array![-73.65234375, 40.9964840144],
                        php_array![-72.6416015625, 40.9467136651],
                        php_array![-72.3559570313, 40.7971774152],
                        php_array![-74.3994140625, 40.5305017757],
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
        stage::project(php_array![
            "_id" => 0,
            "name" => 1,
            "address" => 1,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "GeoShapeWithin", &pipeline)
}
