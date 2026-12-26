//! Upstream: mongodb/mongodb tests/Builder/Accumulator/SetUnionAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testFlowersCollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "flowerFieldA" => 1,
        "flowerFieldB" => 1,
        "allValues" => accumulator::set_union(php_array![
            expression::array_field_path("flowerFieldA")?,
            expression::array_field_path("flowerFieldB")?,
        ])?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline("accumulator", "SetUnionFlowersCollection", &pipeline)
}
