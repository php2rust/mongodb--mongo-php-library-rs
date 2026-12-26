//! Upstream: mongodb/mongodb tests/Builder/Stage/UnsetStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testRemoveASingleField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::unset(php_array!["copies"])?])?;
    assert_same_pipeline("stage", "UnsetRemoveASingleField", &pipeline)
}

#[test]
fn testRemoveEmbeddedFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::unset(php_array![
        "isbn",
        "author.first",
        "copies.warehouse"
    ])?])?;
    assert_same_pipeline("stage", "UnsetRemoveEmbeddedFields", &pipeline)
}

#[test]
fn testRemoveTopLevelFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::unset(php_array!["isbn", "copies"])?])?;
    assert_same_pipeline("stage", "UnsetRemoveTopLevelFields", &pipeline)
}
