//! Upstream: mongodb/mongodb tests/Builder/Query/WhereOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![query::r#where(
            r#"function() {
    return hex_md5(this.name) == "9b53e667f30cd329dca1ec9e6a83e994"
}"#,
        )?])?,
        stage::r#match(php_array![query::expr(expression::function(
            r#"function(name) {
    return hex_md5(name) == "9b53e667f30cd329dca1ec9e6a83e994";
}"#,
            php_array![expression::field_path("name")?],
            "js",
        )?)?])?,
    ])?;
    assert_same_pipeline("query", "WhereExample", &pipeline)
}
