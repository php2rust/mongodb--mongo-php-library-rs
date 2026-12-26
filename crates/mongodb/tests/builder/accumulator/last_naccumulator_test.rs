//! Upstream: mongodb/mongodb tests/Builder/Accumulator/LastNAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testComputingNBasedOnTheGroupKeyForGroup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        php_array!["gameId" => expression::array_field_path("gameId")?],
        php_array![
            "gamescores" => accumulator::last_n(
                expression::array_field_path("score")?,
                expression::cond(
                    expression::eq(expression::array_field_path("gameId")?, "G2")?,
                    1,
                    3,
                )?,
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "LastNComputingNBasedOnTheGroupKeyForGroup",
        &pipeline,
    )
}

#[test]
fn testFindTheLastThreePlayerScoresForASingleGame() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["gameId" => "G1"])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "lastThreeScores" => accumulator::last_n(
                    php_array![
                        expression::array_field_path("playerId")?,
                        expression::array_field_path("score")?,
                    ],
                    3,
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline(
        "accumulator",
        "LastNFindTheLastThreePlayerScoresForASingleGame",
        &pipeline,
    )
}

#[test]
fn testFindingTheLastThreePlayerScoresAcrossMultipleGames() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("gameId")?,
        php_array![
            "playerId" => accumulator::last_n(
                php_array![
                    expression::array_field_path("playerId")?,
                    expression::array_field_path("score")?,
                ],
                3,
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "LastNFindingTheLastThreePlayerScoresAcrossMultipleGames",
        &pipeline,
    )
}

#[test]
fn testUsingSortWithLastN() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::sort(php_array!["score" => Sort::Desc])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "playerId" => accumulator::last_n(
                    php_array![
                        expression::array_field_path("playerId")?,
                        expression::array_field_path("score")?,
                    ],
                    3,
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "LastNUsingSortWithLastN", &pipeline)
}
