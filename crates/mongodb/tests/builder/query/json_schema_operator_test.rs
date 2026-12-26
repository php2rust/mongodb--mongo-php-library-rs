//! Upstream: mongodb/mongodb tests/Builder/Query/JsonSchemaOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![
        query::json_schema(object(php_array![
            "required" => php_array!["name", "major", "gpa", "address"],
            "properties" => object(php_array![
                "name" => object(php_array![
                    "bsonType" => "string",
                    "description" => "must be a string and is required",
                ]),
                "address" => object(php_array![
                    "bsonType" => "object",
                    "required" => php_array!["zipcode"],
                    "properties" => object(php_array![
                        "zipcode" => object(php_array!["bsonType" => "string"]),
                        "street" => object(php_array!["bsonType" => "string"]),
                    ]),
                ]),
            ]),
        ]))?
    ])?])?;
    assert_same_pipeline("query", "JsonSchemaExample", &pipeline)
}
