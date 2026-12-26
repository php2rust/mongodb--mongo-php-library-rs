//! Upstream: mongodb/mongodb tests/Builder/Stage/UnwindStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testGroupByUnwoundValues() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::unwind(
            expression::array_field_path("sizes")?,
            Optional::Undefined,
            true
        )?,
        stage::group(
            expression::field_path("sizes")?,
            php_array![
                "averagePrice" => accumulator::avg(expression::number_field_path("price")?)?,
            ],
        )?,
        stage::sort(php_array!["averagePrice" => Sort::Desc])?,
    ])?;
    assert_same_pipeline("stage", "UnwindGroupByUnwoundValues", &pipeline)
}

#[test]
fn testIncludeArrayIndex() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::unwind(
        expression::array_field_path("sizes")?,
        "arrayIndex",
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "UnwindIncludeArrayIndex", &pipeline)
}

#[test]
fn testPreserveNullAndEmptyArrays() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::unwind(
        expression::array_field_path("sizes")?,
        Optional::Undefined,
        true
    )?])?;
    assert_same_pipeline("stage", "UnwindPreserveNullAndEmptyArrays", &pipeline)
}

#[test]
fn testUnwindArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::unwind(
        expression::array_field_path("sizes")?,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "UnwindUnwindArray", &pipeline)
}

#[test]
fn testUnwindEmbeddedArrays() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::unwind(
            expression::array_field_path("items")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::unwind(
            expression::array_field_path("items.tags")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::group(
            expression::field_path("items.tags")?,
            php_array![
                "totalSalesAmount" => accumulator::sum(expression::multiply(php_array![
                    expression::number_field_path("items.price")?,
                    expression::number_field_path("items.quantity")?,
                ])?)?,
            ],
        )?,
    ])?;
    assert_same_pipeline("stage", "UnwindUnwindEmbeddedArrays", &pipeline)
}
