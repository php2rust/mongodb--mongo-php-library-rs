//! Upstream: mongodb/mongodb tests/Builder/Stage/SortStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testAscendingDescendingSort() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::sort(
        php_array!["age" => Sort::Desc, "posts" => Sort::Asc]
    )?])?;
    assert_same_pipeline("stage", "SortAscendingDescendingSort", &pipeline)
}

#[test]
fn testTextScoreMetadataSort() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::text(
            "operating",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?])?,
        stage::sort(php_array!["score" => Sort::TextScore, "posts" => Sort::Desc])?,
    ])?;
    assert_same_pipeline("stage", "SortTextScoreMetadataSort", &pipeline)
}
