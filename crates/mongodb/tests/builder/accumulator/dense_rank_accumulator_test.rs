//! Upstream: mongodb/mongodb tests/Builder/Accumulator/DenseRankAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testDenseRankPartitionsByADateField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "denseRankOrderDateForState" => accumulator::output_window(
                accumulator::dense_rank()?,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "DenseRankDenseRankPartitionsByADateField",
        &pipeline,
    )
}

#[test]
fn testDenseRankPartitionsByAnIntegerField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["quantity" => Sort::Desc]),
        object(php_array!["denseRankQuantityForState" => accumulator::dense_rank()?]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "DenseRankDenseRankPartitionsByAnIntegerField",
        &pipeline,
    )
}
