//! Upstream: mongodb/mongodb tests/Builder/Search/HasRootOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testCompoundQuery() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::compound(
                Optional::Undefined,
                Optional::Undefined,
                php_array![
                    search::embedded_document(
                        "funding_rounds.investments",
                        search::wildcard(
                            "funding_rounds.investments.financial_org.name",
                            "*Ventures*",
                            true,
                            Optional::Undefined,
                        )?,
                        Optional::Undefined,
                    )?,
                    search::has_root(search::wildcard(
                        "description",
                        "*network*",
                        true,
                        Optional::Undefined,
                    )?)?,
                ],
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
            object(php_array!["path" => "funding_rounds"]),
            true,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
    ])?;
    assert_same_pipeline("search", "HasRootCompoundQuery", &pipeline)
}

#[test]
fn testMultiLevelQuery() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::has_root(search::text(
            "name",
            "Facebook",
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?)?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        php_array!["path" => "funding_rounds"],
        true,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("search", "HasRootMultiLevelQuery", &pipeline)
}

#[test]
fn testSimpleQuery() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::has_root(search::range(
            "founded_year",
            Optional::Undefined,
            2005,
            Optional::Undefined,
            2010,
            Optional::Undefined,
            Optional::Undefined,
        )?)?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        php_array!["path" => "products"],
        true,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("search", "HasRootSimpleQuery", &pipeline)
}
