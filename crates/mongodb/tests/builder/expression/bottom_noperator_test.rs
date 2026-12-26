//! Upstream: mongodb/mongodb tests/Builder/Expression/BottomNOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "bottomScores" => expression::bottom_n(
            3,
            object(php_array!["score" => -1]),
            php_array![
                expression::field_path("playerId")?,
                expression::field_path("score")?,
            ],
            expression::array_field_path("results")?,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "BottomNExample", &pipeline)
}
