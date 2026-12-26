//! Upstream: mongodb/mongodb tests/Builder/Stage/VectorSearchStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, date_time};

#[test]
fn testANNBasic() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            php_array![-0.0016261312, -0.028070757, -0.011342932],
            Optional::Undefined,
            Optional::Undefined,
            150,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchANNBasic", &pipeline)
}

#[test]
fn testANNFilter() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            php_array![0.02421053, -0.022372592, -0.006231137],
            Optional::Undefined,
            query::and(php_array![query::query(
                php_array!["year" => query::lt(1975)?]
            )?])?,
            150,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "plot" => 1,
            "year" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchANNFilter", &pipeline)
}

#[test]
fn testANNWithoutNumCandidates() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            php_array![-0.0016261312, -0.028070757, -0.011342932],
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchANNWithoutNumCandidates", &pipeline)
}

#[test]
fn testAutomatedEmbedding() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            150,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            "time travel",
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchAutomatedEmbedding", &pipeline)
}

#[test]
fn testAutomatedEmbeddingWithModelOverride() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            150,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            "time travel",
            "voyage-3-lite",
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline(
        "stage",
        "VectorSearchAutomatedEmbeddingWithModelOverride",
        &pipeline,
    )
}

#[test]
fn testENN() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            php_array![-0.006954097, -0.009932499, -0.001311474],
            true,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "plot" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchENN", &pipeline)
}

#[test]
fn testNestedField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            5,
            "reviews.comments_embedding",
            php_array![
                0.010745884850621223,
                -0.035673413425683975,
                -0.09298479557037354
            ],
            Optional::Undefined,
            query::query(php_array!["reviews.date" => query::gte(date_time(946684800))?])?,
            100,
            Optional::Undefined,
            php_array!["scoreMode" => "avg"],
            query::query(php_array![
                "address.country" => query::r#in(php_array!["United States"])?,
                "bedrooms" => php_array![query::gte(2)?, query::lte(3)?],
                "property_type" => query::r#in(php_array!["House", "Apartment"])?,
            ])?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "reviews.comments" => 1,
            "_id" => 0,
            "name" => 1,
            "address" => 1,
            "neighborhood_overview" => 1,
            "bedrooms" => 1,
            "property_type" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchNestedField", &pipeline)
}

#[test]
fn testStoredSource() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::vector_search(
            "vector_index",
            10,
            "plot_embedding",
            php_array![
                -0.03994801267981529,
                -0.016522614285349846,
                -0.008775344118475914
            ],
            Optional::Undefined,
            query::and(php_array![
                query::query(php_array!["year" => query::gt(1970)?])?,
                query::query(php_array!["year" => query::lt(2020)?])?,
                query::query(php_array![
                    "genres" => query::r#in(php_array!["Action", "Drama", "Comedy"])?,
                ])?,
            ])?,
            1000,
            true,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "genres" => 1,
            "score" => php_array!["$meta" => "vectorSearchScore"],
        ])?,
    ])?;
    assert_same_pipeline("stage", "VectorSearchStoredSource", &pipeline)
}
