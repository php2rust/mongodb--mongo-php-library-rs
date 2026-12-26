//! Upstream: mongodb/mongodb tests/Operation/FindOneAndReplaceTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::operation::FindOneAndReplace;

use crate::support::*;

fn collection() -> String {
    collection_name("FindOneAndReplaceTest")
}

fn empty() -> Value {
    Value::Array(PhpArray::new())
}

fn replace(replacement: &Value, options: &PhpArray) -> Result<FindOneAndReplace, Thrown> {
    FindOneAndReplace::new(
        &database_name(),
        &collection(),
        &empty(),
        replacement,
        options,
    )
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        FindOneAndReplace::new(
            &database_name(),
            &collection(),
            filter,
            &empty(),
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
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("codec", invalid_document_codec_values()),
            ("projection", invalid_document_values(false)),
            ("returnDocument", invalid_integer_values(true)),
        ],
        |options| replace(&empty(), options),
    );
}

#[test]
fn testConstructorReturnDocumentOption() {
    for return_document in [-1_i64, 0, 3] {
        expect_exception(
            replace(&empty(), &php_array!["returnDocument" => return_document]),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testExplainableCommandDocument() {
    let options = php_array![
        "bypassDocumentValidation" => true,
        "collation" => php_array!["locale" => "fr"],
        "comment" => "explain me",
        "fields" => php_array!["_id" => 0_i64],
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
        "projection" => php_array!["_id" => 0_i64],
        "sort" => php_array!["x" => 1_i64],
        "let" => php_array!["a" => 3_i64],
        "returnDocument" => FindOneAndReplace::RETURN_DOCUMENT_AFTER,
        "typeMap" => php_array!["root" => "array"],
        "writeConcern" => WriteConcern::new(&Value::from("majority"), None, None).unwrap().object(),
    ];
    let operation = FindOneAndReplace::new(
        &database_name(),
        &collection(),
        &Value::Array(php_array!["y" => 2_i64]),
        &Value::Array(php_array!["y" => 3_i64]),
        &options,
    )
    .unwrap();
    let expected = php_array![
        "findAndModify" => collection(),
        "new" => true,
        "collation" => obj(php_array!["locale" => "fr"]),
        "fields" => obj(php_array!["_id" => 0_i64]),
        "let" => obj(php_array!["a" => 3_i64]),
        "query" => obj(php_array!["y" => 2_i64]),
        "sort" => obj(php_array!["x" => 1_i64]),
        "update" => obj(php_array!["y" => 3_i64]),
        "bypassDocumentValidation" => true,
        "comment" => "explain me",
        "hint" => "_id_",
        "maxTimeMS" => 100_i64,
    ];
    assert_command(expected, operation.command_document().unwrap());
}
