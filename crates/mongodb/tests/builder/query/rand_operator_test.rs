//! Upstream: mongodb/mongodb tests/Builder/Query/RandOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testSelectRandomItemsFromACollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![
            0 => query::expr(expression::lt(0.5, expression::rand()?)?)?,
            "district" => 3,
        ])?,
        stage::project(php_array!["_id" => 0, "name" => 1, "registered" => 1])?,
    ])?;
    assert_same_pipeline("query", "RandSelectRandomItemsFromACollection", &pipeline)
}
