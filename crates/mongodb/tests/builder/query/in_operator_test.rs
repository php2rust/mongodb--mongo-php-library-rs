//! Upstream: mongodb/mongodb tests/Builder/Query/InOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, regex};

#[test]
fn testUseTheInOperatorToMatchValuesInAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["tags" => query::r#in(php_array!["home", "school"])?]
    )?])?;
    assert_same_pipeline(
        "query",
        "InUseTheInOperatorToMatchValuesInAnArray",
        &pipeline,
    )
}

#[test]
fn testUseTheInOperatorWithARegularExpression() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["tags" => query::r#in(php_array![regex("^be", ""), regex("^st", "")])?]
    )?])?;
    assert_same_pipeline(
        "query",
        "InUseTheInOperatorWithARegularExpression",
        &pipeline,
    )
}
