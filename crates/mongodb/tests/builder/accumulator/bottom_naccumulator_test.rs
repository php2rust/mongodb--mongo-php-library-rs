//! Upstream: mongodb/mongodb tests/Builder/Accumulator/BottomNAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testComputingNBasedOnTheGroupKeyForGroup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        object(php_array!["gameId" => expression::field_path("gameId")?]),
        php_array![
            "gamescores" => accumulator::bottom_n(
                expression::cond(
                    expression::eq(expression::field_path("gameId")?, "G2")?,
                    1,
                    3,
                )?,
                object(php_array!["score" => Sort::Desc]),
                expression::field_path("score")?,
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "BottomNComputingNBasedOnTheGroupKeyForGroup",
        &pipeline,
    )
}

#[test]
fn testFindTheThreeLowestScores() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["gameId" => "G1"])?,
        stage::group(
            expression::field_path("gameId")?,
            php_array![
                "playerId" => accumulator::bottom_n(
                    3,
                    object(php_array!["score" => Sort::Desc]),
                    php_array![
                        expression::field_path("playerId")?,
                        expression::field_path("score")?,
                    ],
                )?,
            ],
        )?,
    ])?;
    assert_same_pipeline("accumulator", "BottomNFindTheThreeLowestScores", &pipeline)
}

#[test]
fn testFindingTheThreeLowestScoreDocumentsAcrossMultipleGames() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("gameId")?,
        php_array![
            "playerId" => accumulator::bottom_n(
                3,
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
        "BottomNFindingTheThreeLowestScoreDocumentsAcrossMultipleGames",
        &pipeline,
    )
}
