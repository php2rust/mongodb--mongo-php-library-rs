//! Upstream: mongodb/mongodb tests/Builder/Search/QueryStringOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testBooleanOperatorQueries() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::query_string("title", "Rocky AND (IV OR 4 OR Four)")?,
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
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "QueryStringBooleanOperatorQueries", &pipeline)
}
