//! Upstream: mongodb/mongodb tests/Builder/Query/AllOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testUseAllToMatchValues() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(
        php_array!["tags" => query::all(php_array!["appliance", "school", "book"])?]
    )?])?;
    assert_same_pipeline("query", "AllUseAllToMatchValues", &pipeline)
}

#[test]
fn testUseAllWithElemMatch() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        "qty" => query::all(php_array![
            query::elem_match(query::query(php_array!["size" => "M", "num" => query::gt(50)?])?)?,
            query::elem_match(query::query(php_array!["num" => 100, "color" => "green"])?)?,
        ])?,
    ])?])?;
    assert_same_pipeline("query", "AllUseAllWithElemMatch", &pipeline)
}
