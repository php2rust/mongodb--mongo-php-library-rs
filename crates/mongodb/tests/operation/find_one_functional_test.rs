//! Upstream: mongodb/mongodb tests/Operation/FindOneFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::FindOne;

use crate::support::*;

#[test]
fn testTypeMapOption() {
    let foo = || php_array!["foo" => "bar"];
    let cases = [
        (
            php_array!["root" => "array", "document" => "array"],
            Value::Array(php_array!["_id" => 1_i64, "x" => foo()]),
        ),
        (
            php_array!["root" => "object", "document" => "array"],
            object(php_array!["_id" => 1_i64, "x" => foo()]),
        ),
        (
            php_array!["root" => "array", "document" => "stdClass"],
            Value::Array(php_array!["_id" => 1_i64, "x" => object(foo())]),
        ),
    ];
    for (index, (type_map, expected)) in cases.into_iter().enumerate() {
        let Some(fixture) = functional(&format!("FindOneFunctionalTest.testTypeMapOption{index}"))
        else {
            return;
        };
        fixture.create_test_objects(1);
        let document = FindOne::new(
            &fixture.database,
            &fixture.collection,
            &Value::Array(PhpArray::new()),
            &php_array!["typeMap" => type_map],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
        assert_equals(&expected, &document);
    }
}
