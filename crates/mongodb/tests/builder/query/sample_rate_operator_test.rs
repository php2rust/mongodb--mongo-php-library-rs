//! Upstream: mongodb/mongodb tests/Builder/Query/SampleRateOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::sample_rate(0.33)?])?,
        stage::count("numMatches")?,
    ])?;
    assert_same_pipeline("query", "SampleRateExample", &pipeline)
}
