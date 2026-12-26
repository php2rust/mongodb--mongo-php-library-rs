//! Upstream: mongodb/mongodb tests/Builder/Stage/SortByCountStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::unwind(
            expression::array_field_path("tags")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::sort_by_count(expression::array_field_path("tags")?)?,
    ])?;
    assert_same_pipeline("stage", "SortByCountExample", &pipeline)
}
