//! Upstream: mongodb/mongodb tests/Builder/Expression/ArrayToObjectOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testArrayToObjectExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "item" => 1,
        "dimensions" => expression::array_to_object(expression::array_field_path("dimensions")?)?,
    ])?])?;
    assert_same_pipeline("expression", "ArrayToObjectArrayToObjectExample", &pipeline)
}

#[test]
fn testObjectToArrayAndArrayToObjectExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "instock" => expression::object_to_array(expression::object_field_path("instock")?)?,
        ])?,
        stage::add_fields(php_array![
            "instock" => expression::concat_arrays(php_array![
                expression::array_field_path("instock")?,
                php_array![object(php_array![
                    "k" => "total",
                    "v" => expression::sum(php_array![expression::field_path("instock.v")?])?,
                ])],
            ])?,
        ])?,
        stage::add_fields(php_array![
            "instock" => expression::array_to_object(expression::array_field_path("instock")?)?,
        ])?,
    ])?;
    assert_same_pipeline(
        "expression",
        "ArrayToObjectObjectToArrayAndArrayToObjectExample",
        &pipeline,
    )
}
