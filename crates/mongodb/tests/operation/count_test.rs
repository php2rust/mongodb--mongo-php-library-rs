//! Upstream: mongodb/mongodb tests/Operation/CountTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::ReadConcern;
use php2rs_mongodb_mongodb::operation::Count;

use crate::support::*;

fn collection() -> String {
    collection_name("CountTest")
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        Count::new(&database_name(), &collection(), filter, &PhpArray::new())
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("collation", invalid_document_values(false)),
            ("hint", invalid_hint_values()),
            ("limit", invalid_integer_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("readConcern", invalid_read_concern_values(false)),
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
            ("skip", invalid_integer_values(false)),
        ],
        |options| {
            Count::new(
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
        "hint" => "_id_",
        "limit" => 10_i64,
        "skip" => 20_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "maxTimeMS" => 100_i64,
    ];
    let operation = Count::new(
        &database_name(),
        &collection(),
        &Value::Array(php_array!["x" => 1_i64]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "count" => collection(),
        "query" => obj(php_array!["x" => 1_i64]),
        "collation" => obj(php_array!["locale" => "fr"]),
        "hint" => "_id_",
        "comment" => "explain me",
        "limit" => 10_i64,
        "skip" => 20_i64,
        "maxTimeMS" => 100_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
    ];
    assert_command(expected, operation.command_document());
}
