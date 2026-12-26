//! Upstream: mongodb/mongodb tests/Builder/Query/SizeOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testQueryAnArrayByArrayLength() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["tags" => query::size(3)?]
    )?])?;
    assert_same_pipeline("query", "SizeQueryAnArrayByArrayLength", &pipeline)
}
