//! Upstream: mongodb/mongodb tests/Builder/Accumulator/TopAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testFindTheTopScore() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["gameId" => "G1"])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "playerId" => accumulator::top(
                    object(php_array!["score" => Sort::Desc]),
                    php_array![
                        expression::field_path("playerId")?,
                        expression::field_path("score")?,
                    ],
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "TopFindTheTopScore", &pipeline)
}

#[test]
fn testFindTheTopScoreAcrossMultipleGames() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("gameId")?,
        php_array![
            "playerId" => accumulator::top(
                object(php_array!["score" => Sort::Desc]),
                php_array![
                    expression::field_path("playerId")?,
                    expression::field_path("score")?,
                ],
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "TopFindTheTopScoreAcrossMultipleGames",
        &pipeline,
    )
}
