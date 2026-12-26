//! Upstream: mongodb/mongodb tests/Builder/Search/VectorSearchOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, search, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testANNBasic() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::vector_search(
                "plot_embedding",
                php_array![-0.001_626_131_2, -0.028_070_757, -0.011_342_932],
                10,
                Optional::Undefined,
                150,
                Optional::Undefined,
                Optional::Undefined,
            )?,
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
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => expression::meta("searchScore")?,
        ])?,
    ])?;
    assert_same_pipeline("search", "VectorSearchANNBasic", &pipeline)
}

#[test]
fn testANNFilter() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::vector_search(
                "plot_embedding",
                php_array![0.024_210_53, -0.022_372_592, -0.006_231_137],
                10,
                Optional::Undefined,
                150,
                search::range(
                    "year",
                    Optional::Undefined,
                    Optional::Undefined,
                    1975,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                Optional::Undefined,
            )?,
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
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "title" => 1,
            "plot" => 1,
            "year" => 1,
            "score" => expression::meta("searchScore")?,
        ])?,
    ])?;
    assert_same_pipeline("search", "VectorSearchANNFilter", &pipeline)
}

#[test]
fn testANNWithoutNumCandidates() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::vector_search(
                "plot_embedding",
                php_array![-0.001_626_131_2, -0.028_070_757, -0.011_342_932],
                10,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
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
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => expression::meta("searchScore")?,
        ])?,
    ])?;
    assert_same_pipeline("search", "VectorSearchANNWithoutNumCandidates", &pipeline)
}

#[test]
fn testENN() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::vector_search(
                "plot_embedding",
                php_array![-0.006_954_097, -0.009_932_499, -0.001_311_474],
                10,
                true,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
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
            Optional::Undefined,
        )?,
        stage::project(php_array![
            "_id" => 0,
            "plot" => 1,
            "title" => 1,
            "score" => expression::meta("searchScore")?,
        ])?,
    ])?;
    assert_same_pipeline("search", "VectorSearchENN", &pipeline)
}
