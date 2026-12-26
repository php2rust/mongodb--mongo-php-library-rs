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
            php_array![-0.001_626_131_2, -0.028_070_757, -0.011_342_932],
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
            php_array![0.024_210_53, -0.022_372_592, -0.006_231_137],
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
            php_array![-0.001_626_131_2, -0.028_070_757, -0.011_342_932],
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
            php_array![-0.006_954_097, -0.009_932_499, -0.001_311_474],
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
                0.010_745_884_850_621_223,
                -0.035_673_413_425_683_975,
                -0.092_984_795_570_373_54
            ],
            Optional::Undefined,
            query::query(php_array!["reviews.date" => query::gte(date_time(946_684_800))?])?,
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
                -0.039_948_012_679_815_29,
                -0.016_522_614_285_349_846,
                -0.008_775_344_118_475_914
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
