//! Upstream: mongodb/mongodb tests/Builder/Expression/ToHashedIndexKeyOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![object(php_array!["val" => "string to hash"])])?,
        stage::add_fields(php_array![
            "hashedVal" => expression::to_hashed_index_key(expression::string_field_path("val")?)?,
        ])?,
    ])?;
    assert_same_pipeline("expression", "ToHashedIndexKeyExample", &pipeline)
}
