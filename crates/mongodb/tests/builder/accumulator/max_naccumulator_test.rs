//! Upstream: mongodb/mongodb tests/Builder/Accumulator/MaxNAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testComputingNBasedOnTheGroupKeyForGroup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        object(php_array!["gameId" => expression::field_path("gameId")?]),
        php_array![
            "gamescores" => accumulator::max_n(
                php_array![
                    expression::field_path("score")?,
                    expression::field_path("playerId")?,
                ],
                expression::cond(
                    expression::eq(expression::field_path("gameId")?, "G2")?,
                    1,
                    3,
                )?,
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "MaxNComputingNBasedOnTheGroupKeyForGroup",
        &pipeline,
    )
}

#[test]
fn testFindTheMaximumThreeScoresForASingleGame() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["gameId" => "G1"])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "maxThreeScores" => accumulator::max_n(
                    php_array![
                        expression::field_path("score")?,
                        expression::field_path("playerId")?,
                    ],
                    3,
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline(
        "accumulator",
        "MaxNFindTheMaximumThreeScoresForASingleGame",
        &pipeline,
    )
}

#[test]
fn testFindingTheMaximumThreeScoresAcrossMultipleGames() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("gameId")?,
        php_array![
            "maxScores" => accumulator::max_n(
                php_array![
                    expression::field_path("score")?,
                    expression::field_path("playerId")?,
                ],
                3,
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "MaxNFindingTheMaximumThreeScoresAcrossMultipleGames",
        &pipeline,
    )
}
