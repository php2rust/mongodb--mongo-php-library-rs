//! Upstream: mongodb/mongodb tests/Operation/ReplaceOneTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::operation::ReplaceOne;

use crate::support::*;

fn collection() -> String {
    collection_name("ReplaceOneTest")
}

fn replace(replacement: &Value, options: &PhpArray) -> Result<ReplaceOne, Thrown> {
    ReplaceOne::new(
        &database_name(),
        &collection(),
        &Value::Array(php_array!["x" => 1_i64]),
        replacement,
        options,
    )
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        ReplaceOne::new(
            &database_name(),
            &collection(),
            filter,
            &Value::Array(php_array!["y" => 1_i64]),
            &PhpArray::new(),
        )
    });
}

#[test]
fn testConstructorReplacementArgumentTypeCheck() {
    document_argument_checks(|replacement| replace(replacement, &PhpArray::new()));
}

#[test]
fn testConstructorReplacementArgument() {
    for replacement in replacement_documents() {
        replace(&replacement, &PhpArray::new()).unwrap();
    }
}

#[test]
fn testConstructorReplacementArgumentProhibitsUpdateDocument() {
    for replacement in update_documents() {
        expect_exception_message(
            replace(&replacement, &PhpArray::new()),
            INVALID_ARGUMENT,
            "First key in $replacement is an update operator",
        );
    }
}

#[test]
fn testConstructorReplacementArgumentProhibitsUpdatePipeline() {
    let mut replacements = update_pipelines();
    replacements.extend(empty_update_pipelines_excluding_array());
    for replacement in replacements {
        let thrown = expect_exception(replace(&replacement, &PhpArray::new()), INVALID_ARGUMENT);
        let message = thrown.message.to_string_lossy();
        assert!(
            message.contains("$replacement is an update pipeline")
                || message
                    .contains("Expected $replacement to have type \"document\" (array or object)"),
            "{message}"
        );
    }
}

#[test]
fn testConstructorOptionsTypeCheck() {
    option_type_checks(
        vec![("codec", invalid_document_codec_values())],
        |options| replace(&Value::Array(php_array!["y" => 1_i64]), options),
    );
}

#[test]
fn testCodecRejectsInvalidDocuments() {
    rejects_unencodable_values(|options| {
        ReplaceOne::new("db", "coll", &j("{'x': 1}"), &j("{'y': 1}"), options)
    });
}
