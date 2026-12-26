//! Upstream: mongodb/mongodb tests/Operation/WatchTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::operation::Watch;

use crate::fixtures::test_document_codec;
use crate::support::*;

/// Watches the test's collection.
fn watch(test: &str, pipeline: &str, options: &PhpArray) -> Option<Result<Watch, Thrown>> {
    let Some(manager) = manager() else {
        skipped(test);
        return None;
    };
    Some(Watch::new(
        &manager,
        Some(&database_name()),
        Some(&collection_name(test)),
        &ja(pipeline),
        options,
    ))
}

#[test]
fn testConstructorCollectionNameShouldBeNullIfDatabaseNameIsNull() {
    let Some(manager) = manager() else {
        return skipped("WatchTest");
    };
    expect_exception_message(
        Watch::new(
            &manager,
            None,
            Some("foo"),
            &PhpArray::new(),
            &PhpArray::new(),
        ),
        INVALID_ARGUMENT,
        "$collectionName should also be null if $databaseName is null",
    );
}

#[test]
fn testConstructorPipelineArgumentMustBeAList() {
    let Some(result) = watch(
        "WatchTest",
        "{'foo': {'$match': {'x': 1}}}",
        &PhpArray::new(),
    ) else {
        return;
    };
    expect_exception_message(
        result,
        INVALID_ARGUMENT,
        "$pipeline is not a valid aggregation pipeline",
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    let timestamps = invalid_object_values(false);
    for options in option_data_provider(vec![
        ("batchSize", invalid_integer_values(false)),
        ("codec", invalid_document_codec_values()),
        ("collation", invalid_document_values(false)),
        ("fullDocument", invalid_string_values(true)),
        ("fullDocumentBeforeChange", invalid_string_values(false)),
        ("maxAwaitTimeMS", invalid_integer_values(false)),
        ("readConcern", invalid_read_concern_values(false)),
        ("readPreference", invalid_read_preference_values(true)),
        ("resumeAfter", invalid_document_values(false)),
        ("session", invalid_session_values(false)),
        ("startAfter", invalid_document_values(false)),
        ("startAtOperationTime", timestamps),
        ("typeMap", invalid_array_values(false)),
    ]) {
        let Some(result) = watch("WatchTest", "[]", &options) else {
            return;
        };
        expect_exception(result, INVALID_ARGUMENT);
    }
}

#[test]
fn testConstructorRejectsCodecAndTypemap() {
    let options = php_array![
        "codec" => test_document_codec(),
        "typeMap" => php_array!["root" => Value::from("array")],
    ];
    let Some(result) = watch("WatchTest", "[]", &options) else {
        return;
    };
    expect_exception_message(
        result,
        INVALID_ARGUMENT,
        "Cannot provide both \"codec\" and \"typeMap\" options",
    );
}
