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
                        php_array![-74.399_414_062_5, 40.530_501_775_7],
                        php_array![-74.729_003_906_3, 40.580_584_664_1],
                        php_array![-74.772_949_218_8, 40.946_713_665_1],
                        php_array![-74.069_824_218_8, 41.129_021_347_5],
                        php_array![-73.652_343_75, 40.996_484_014_4],
                        php_array![-72.641_601_562_5, 40.946_713_665_1],
                        php_array![-72.355_957_031_3, 40.797_177_415_2],
                        php_array![-74.399_414_062_5, 40.530_501_775_7],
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
