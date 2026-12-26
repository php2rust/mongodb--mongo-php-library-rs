//! Upstream: mongodb/mongodb tests/Builder/Expression/StrLenCPOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSingleByteAndMultibyteCharacterSet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "name" => 1,
        "length" => expression::str_len_cp(expression::string_field_path("name")?)?,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "StrLenCPSingleByteAndMultibyteCharacterSet",
        &pipeline,
    )
}
