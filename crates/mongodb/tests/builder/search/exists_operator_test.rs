//! Upstream: mongodb/mongodb tests/Builder/Search/ExistsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testBasic() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::exists("type", Optional::Undefined)?,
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
    )?])?;
    assert_same_pipeline("search", "ExistsBasic", &pipeline)
}

#[test]
fn testCompound() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::compound(
            php_array![
                search::exists("type", Optional::Undefined)?,
                search::text(
                    "type",
                    "apple",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
            ],
            Optional::Undefined,
            search::text(
                "description",
                "fuji",
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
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
    )?])?;
    assert_same_pipeline("search", "ExistsCompound", &pipeline)
}

#[test]
fn testEmbedded() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::exists("quantities.lemons", Optional::Undefined)?,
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
    )?])?;
    assert_same_pipeline("search", "ExistsEmbedded", &pipeline)
}
