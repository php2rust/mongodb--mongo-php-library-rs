//! Upstream: mongodb/mongodb tests/Operation/FindOneAndDeleteTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::operation::FindOneAndDelete;

use crate::support::*;

fn collection() -> String {
    collection_name("FindOneAndDeleteTest")
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        FindOneAndDelete::new(&database_name(), &collection(), filter, &PhpArray::new())
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![("projection", invalid_document_values(false))],
        |options| {
            FindOneAndDelete::new(
                &database_name(),
                &collection(),
                &Value::Array(PhpArray::new()),
                options,
            )
        },
    );
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "sort" => php_array!["x" => 1_i64],
        "let" => php_array!["a" => 3_i64],
        "projection" => php_array!["_id" => 0_i64],
        "typeMap" => php_array!["root" => "array"],
        "writeConcern" => WriteConcern::new(&Value::from("majority"), None, None).unwrap().object(),
    ];
    let operation = FindOneAndDelete::new(
        &database_name(),
        &collection(),
        &Value::Array(php_array!["y" => 2_i64]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "findAndModify" => collection(),
        "collation" => obj(php_array!["locale" => "fr"]),
        "fields" => obj(php_array!["_id" => 0_i64]),
        "let" => obj(php_array!["a" => 3_i64]),
        "query" => obj(php_array!["y" => 2_i64]),
        "sort" => obj(php_array!["x" => 1_i64]),
        "comment" => "explain me",
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "remove" => true,
    ];
    assert_command(expected, operation.command_document().unwrap());
}
