//! Upstream: mongodb/mongodb tests/Builder/Expression/ObjectToArrayOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testObjectToArrayExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "dimensions" => expression::object_to_array(expression::field_path("dimensions")?)?,
    ])?])?;
    assert_same_pipeline("expression", "ObjectToArrayObjectToArrayExample", &pipeline)
}

#[test]
fn testObjectToArrayToSumNestedFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::project(php_array![
            "warehouses" => expression::object_to_array(expression::object_field_path("instock")?)?,
        ])?,
        stage::unwind(
            expression::array_field_path("warehouses")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::group(
            expression::field_path("warehouses.k")?,
            php_array![
                "total" => accumulator::sum(expression::field_path("warehouses.v")?)?,
            ],
        )?,
    ])?;
    assert_same_pipeline(
        "expression",
        "ObjectToArrayObjectToArrayToSumNestedFields",
        &pipeline,
    )
}
