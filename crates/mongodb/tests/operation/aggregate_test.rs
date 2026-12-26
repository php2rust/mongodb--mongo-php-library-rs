//! Upstream: mongodb/mongodb tests/Operation/AggregateTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference, WriteConcern};
use php2rs_mongodb_mongodb::operation::Aggregate;

use crate::support::*;

fn collection() -> String {
    collection_name("AggregateTest")
}

fn match_x() -> PhpArray {
    php_array!["$match" => php_array!["x" => 1_i64]]
}

#[test]
fn testConstructorPipelineArgumentMustBeAList() {
    expect_exception_message(
        Aggregate::new(
            &database_name(),
            Some(&collection()),
            &php_array![1_i64 => match_x()],
            &PhpArray::new(),
        ),
        INVALID_ARGUMENT,
        "$pipeline is not a valid aggregation pipeline",
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("allowDiskUse", invalid_boolean_values(false)),
            ("batchSize", invalid_integer_values(false)),
            ("bypassDocumentValidation", invalid_boolean_values(false)),
            ("codec", invalid_document_codec_values()),
            ("collation", invalid_document_values(false)),
            ("hint", invalid_hint_values()),
            ("let", invalid_document_values(false)),
            ("explain", invalid_boolean_values(false)),
            ("maxAwaitTimeMS", invalid_integer_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("readConcern", invalid_read_concern_values(false)),
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
            ("typeMap", invalid_array_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| {
            Aggregate::new(
                &database_name(),
                Some(&collection()),
                &PhpArray::list([Value::Array(match_x())]),
                options,
            )
        },
    );
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "allowDiskUse" => true,
        "batchSize" => 100_i64,
        "bypassDocumentValidation" => true,
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "hint" => "_id_",
        "let" => php_array!["a" => 1_i64],
        "maxTimeMS" => 100_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "readPreference" => ReadPreference::new(ReadPreference::SECONDARY_PREFERRED).unwrap().object(),
        "typeMap" => php_array!["root" => "array", "document" => "array"],
        "writeConcern" => WriteConcern::new(&Value::Int(0), None, None).unwrap().object(),
    ];
    let project = || php_array!["$project" => php_array!["_id" => 0_i64]];
    let operation = Aggregate::new(
        &database_name(),
        Some(&collection()),
        &PhpArray::list([Value::Array(project())]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "aggregate" => collection(),
        "pipeline" => PhpArray::list([Value::Array(project())]),
        "allowDiskUse" => true,
        "bypassDocumentValidation" => true,
        "collation" => obj(php_array!["locale" => "fr"]),
        "comment" => "explain me",
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "let" => obj(php_array!["a" => 1_i64]),
        "cursor" => php_array!["batchSize" => 100_i64],
    ];
    assert_command(expected, operation.command_document());
}
