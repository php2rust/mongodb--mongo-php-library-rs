//! Upstream: mongodb/mongodb tests/Builder/Accumulator/FirstNAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testComputingNBasedOnTheGroupKeyForGroup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        object(php_array!["gameId" => expression::field_path("gameId")?]),
        php_array![
            "gamescores" => accumulator::first_n(
                expression::field_path("score")?,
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
        "FirstNComputingNBasedOnTheGroupKeyForGroup",
        &pipeline,
    )
}

#[test]
fn testFindTheFirstThreePlayerScoresForASingleGame() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["gameId" => "G1"])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "firstThreeScores" => accumulator::first_n(
                    php_array![
                        expression::field_path("playerId")?,
                        expression::field_path("score")?,
                    ],
                    3,
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline(
        "accumulator",
        "FirstNFindTheFirstThreePlayerScoresForASingleGame",
        &pipeline,
    )
}

#[test]
fn testFindingTheFirstThreePlayerScoresAcrossMultipleGames() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("gameId")?,
        php_array![
            "playerId" => accumulator::first_n(
                php_array![
                    expression::field_path("playerId")?,
                    expression::field_path("score")?,
                ],
                3,
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "FirstNFindingTheFirstThreePlayerScoresAcrossMultipleGames",
        &pipeline,
    )
}

#[test]
fn testNullAndMissingValues() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![
            object(php_array!["playerId" => "PlayerA", "gameId" => "G1", "score" => 1]),
            object(php_array!["playerId" => "PlayerB", "gameId" => "G1", "score" => 2]),
            object(php_array!["playerId" => "PlayerC", "gameId" => "G1", "score" => 3]),
            object(php_array!["playerId" => "PlayerD", "gameId" => "G1"]),
            object(php_array!["playerId" => "PlayerE", "gameId" => "G1", "score" => Value::Null]),
        ])?,
        stage::group(
            expression::string_field_path("gameId")?,
            php_array![
                "firstFiveScores" => accumulator::first_n(
                    expression::field_path("score")?,
                    5,
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "FirstNNullAndMissingValues", &pipeline)
}

#[test]
fn testUsingSortWithFirstN() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::sort(php_array!["score" => Sort::Desc])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "playerId" => accumulator::first_n(
                    php_array![
                        expression::field_path("playerId")?,
                        expression::field_path("score")?,
                    ],
                    3,
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "FirstNUsingSortWithFirstN", &pipeline)
}
