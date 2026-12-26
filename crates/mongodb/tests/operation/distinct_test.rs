//! Upstream: mongodb/mongodb tests/Operation/DistinctTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference};
use php2rs_mongodb_mongodb::operation::Distinct;

use crate::support::*;

fn collection() -> String {
    collection_name("DistinctTest")
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        Distinct::new(
            &database_name(),
            &collection(),
            "x",
            filter,
            &PhpArray::new(),
        )
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("collation", invalid_document_values(false)),
            ("hint", invalid_hint_values()),
            ("maxTimeMS", invalid_integer_values(false)),
            ("readConcern", invalid_read_concern_values(false)),
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
            ("typeMap", invalid_array_values(false)),
        ],
        |options| {
            Distinct::new(
                &database_name(),
                &collection(),
                "x",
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
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "comment" => "explain me",
        "readPreference" => ReadPreference::new(ReadPreference::SECONDARY_PREFERRED).unwrap().object(),
        "typeMap" => php_array!["root" => "array"],
    ];
    let operation = Distinct::new(
        &database_name(),
        &collection(),
        "f",
        &Value::Array(php_array!["x" => 1_i64]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "distinct" => collection(),
        "key" => "f",
        "query" => obj(php_array!["x" => 1_i64]),
        "collation" => obj(php_array!["locale" => "fr"]),
        "hint" => "_id_",
        "comment" => "explain me",
        "maxTimeMS" => 100_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
    ];
    assert_command(expected, operation.command_document());
}
