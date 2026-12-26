//! Upstream: mongodb/mongodb tests/Builder/Expression/SortArrayOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, expression, stage};

use crate::builder::support::{assert_same_pipeline, decimal128, object};

#[test]
fn testSortAnArrayOfIntegers() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "result" => expression::sort_array(php_array![1, 4, 1, 6, 12, 5], Sort::Asc)?,
    ])?])?;
    assert_same_pipeline("expression", "SortArraySortAnArrayOfIntegers", &pipeline)
}

#[test]
fn testSortOnAField() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "result" => expression::sort_array(
            expression::array_field_path("team")?,
            object(php_array!["name" => Sort::Asc]),
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SortArraySortOnAField", &pipeline)
}

#[test]
fn testSortOnASubfield() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "result" => expression::sort_array(
            expression::array_field_path("team")?,
            php_array!["address.city" => Sort::Desc],
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SortArraySortOnASubfield", &pipeline)
}

#[test]
fn testSortOnMixedTypeFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "result" => expression::sort_array(
            php_array![
                20,
                4,
                object(php_array!["a" => "Free"]),
                6,
                21,
                5,
                "Gratis",
                php_array!["a" => Value::Null],
                object(php_array!["a" => object(php_array!["sale" => true, "price" => 19])]),
                decimal128("10.23"),
                php_array!["a" => "On sale"],
            ],
            Sort::Asc,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SortArraySortOnMixedTypeFields", &pipeline)
}

#[test]
fn testSortOnMultipleFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => 0,
        "result" => expression::sort_array(
            expression::array_field_path("team")?,
            object(php_array!["age" => Sort::Desc, "name" => Sort::Asc]),
        )?,
    ])?])?;
    assert_same_pipeline("expression", "SortArraySortOnMultipleFields", &pipeline)
}
