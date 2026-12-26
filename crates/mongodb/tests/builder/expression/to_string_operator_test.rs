//! Upstream: mongodb/mongodb tests/Builder/Expression/ToStringOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::add_fields(php_array![
            "convertedZipCode" => expression::to_string(expression::string_field_path("zipcode")?)?,
        ])?,
        stage::sort(php_array!["convertedZipCode" => Sort::Asc])?,
    ])?;
    assert_same_pipeline("expression", "ToStringExample", &pipeline)
}
