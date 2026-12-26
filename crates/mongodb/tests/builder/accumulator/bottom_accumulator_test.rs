//! Upstream: mongodb/mongodb tests/Builder/Accumulator/BottomAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testFindTheBottomScore() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["gameId" => "G1"])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "playerId" => accumulator::bottom(
                    object(php_array!["score" => Sort::Desc]),
                    php_array![
                        expression::field_path("playerId")?,
                        expression::field_path("score")?,
                    ],
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "BottomFindTheBottomScore", &pipeline)
}

#[test]
fn testFindingTheBottomScoreAcrossMultipleGames() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("gameId")?,
        php_array![
            "playerId" => accumulator::bottom(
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
        "BottomFindingTheBottomScoreAcrossMultipleGames",
        &pipeline,
    )
}
