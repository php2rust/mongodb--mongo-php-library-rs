//! Upstream: mongodb/mongodb tests/Builder/Stage/ScoreFusionStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{
    FluentPipelineFactory, Optional, Pipeline, expression, search, stage,
};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::score_fusion(
            php_array![
                "pipelines" => php_array![
                    "searchOne" => Pipeline::new(&php_array![stage::vector_search(
                        "vector_index",
                        10,
                        "plot_embedding",
                        php_array![-0.001_626_131_2, -0.028_070_757, -0.011_342_932],
                        Optional::Undefined,
                        Optional::Undefined,
                        150,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?])?,
                    "searchTwo" => Pipeline::new(&php_array![stage::search(
                        search::text(
                            "<FIELD_NAME>",
                            "<QUERY_TERM>",
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                        "<INDEX_NAME>",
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
                    )?])?,
                ],
                "normalization" => "sigmoid",
            ],
            php_array![
                "method" => "expression",
                "expression" => expression::sum(php_array![
                    expression::multiply(php_array![expression::variable("searchOne")?, 10])?,
                    expression::variable("searchTwo")?,
                ])?,
            ],
            true,
        )?,
        stage::project(php_array![
            "_id" => 1,
            "title" => 1,
            "plot" => 1,
            "scoreDetails" => expression::meta("scoreDetails")?,
        ])?,
        stage::limit(20)?,
    ])?;
    assert_same_pipeline("stage", "ScoreFusionExample", &pipeline)
}

#[test]
fn testExampleFluent() -> Result<(), Thrown> {
    let pipeline = FluentPipelineFactory::new()
        .score_fusion(
            php_array![
                "pipelines" => php_array![
                    "searchOne" => Pipeline::new(&php_array![stage::vector_search(
                        "vector_index",
                        10,
                        "plot_embedding",
                        php_array![-0.001_626_131_2, -0.028_070_757, -0.011_342_932],
                        Optional::Undefined,
                        Optional::Undefined,
                        150,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?])?,
                    "searchTwo" => Pipeline::new(&php_array![stage::search(
                        search::text(
                            "<FIELD_NAME>",
                            "<QUERY_TERM>",
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                        "<INDEX_NAME>",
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
                    )?])?,
                ],
                "normalization" => "sigmoid",
            ],
            php_array![
                "method" => "expression",
                "expression" => expression::sum(php_array![
                    expression::multiply(php_array![expression::variable("searchOne")?, 10])?,
                    expression::variable("searchTwo")?,
                ])?,
            ],
            true,
        )?
        .project(php_array![
            "_id" => 1,
            "title" => 1,
            "plot" => 1,
            "scoreDetails" => expression::meta("scoreDetails")?,
        ])?
        .limit(20)?
        .pipeline()?;
    assert_same_pipeline("stage", "ScoreFusionExample", &pipeline)
}
