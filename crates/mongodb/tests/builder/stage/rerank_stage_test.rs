//! Upstream: mongodb/mongodb tests/Builder/Stage/RerankStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::query(php_array![
            "plot" => php_array![
                query::exists(true)?,
                query::r#type(php_array!["string"])?,
            ],
        ])?])?,
        stage::sort(php_array!["released" => -1])?,
        stage::rerank(
            "rerank-2.5",
            object(php_array![
                "text" => "a group of heroes band together to stop a powerful enemy and save the world\n",
            ]),
            php_array!["title", "plot"],
            100,
        )?,
        stage::add_fields(php_array!["rerankScore" => expression::meta("score")?])?,
        stage::limit(10)?,
        stage::project(php_array!["_id" => 0, "title" => 1, "plot" => 1, "rerankScore" => 1])?,
    ])?;
    assert_same_pipeline("stage", "RerankExample", &pipeline)
}
