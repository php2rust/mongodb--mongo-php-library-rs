//! Upstream: mongodb/mongodb tests/Builder/Accumulator/ConcatArraysAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testWarehouseCollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "items" => accumulator::concat_arrays(php_array![
            expression::array_field_path("instock")?,
            expression::array_field_path("ordered")?,
        ])?,
    ])?])?;
    assert_same_pipeline("accumulator", "ConcatArraysWarehouseCollection", &pipeline)
}
