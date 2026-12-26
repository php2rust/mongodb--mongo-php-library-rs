//! Upstream: mongodb/mongodb tests/Builder/Expression/SimilarityDotProductOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "raw" => expression::similarity_dot_product(
            php_array!["$a", "$b"],
            Optional::Undefined,
        )?,
        "normalized" => expression::similarity_dot_product(php_array!["$a", "$b"], true)?,
    ])?])?;
    assert_same_pipeline("expression", "SimilarityDotProductExample", &pipeline)
}
