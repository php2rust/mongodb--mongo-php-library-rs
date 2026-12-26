//! Upstream: mongodb/mongodb tests/Builder/Search/WildcardOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testEscapeCharacterExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::wildcard("title", "*\\?", Optional::Undefined, Optional::Undefined)?,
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
        stage::limit(5)?,
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "WildcardEscapeCharacterExample", &pipeline)
}

#[test]
fn testWildcardPath() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::wildcard(
                php_array!["wildcard" => "*"],
                "Wom?n *",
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
        stage::limit(5)?,
        stage::project(php_array!["_id" => 0, "title" => 1])?,
    ])?;
    assert_same_pipeline("search", "WildcardWildcardPath", &pipeline)
}
