//! Upstream: mongodb/mongodb tests/Builder/Accumulator/RankAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testRankPartitionsByADateField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array!["rankOrderDateForState" => accumulator::rank()?]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "RankRankPartitionsByADateField", &pipeline)
}

#[test]
fn testRankPartitionsByAnIntegerField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["quantity" => Sort::Desc]),
        object(php_array!["rankQuantityForState" => accumulator::rank()?]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "RankRankPartitionsByAnIntegerField",
        &pipeline,
    )
}
