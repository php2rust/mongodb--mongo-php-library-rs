//! Upstream: mongodb/mongodb tests/Operation/BulkWriteTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::operation::BulkWrite;

use crate::fixtures::test_document_codec;
use crate::support::*;

/// `new BulkWrite($this->getDatabaseName(), $this->getCollectionName(),
/// $operations)`, with `?0` for `value`.
#[track_caller]
fn new(
    operations: &str,
    value: &Value,
) -> Result<BulkWrite, php2rs_compatibility_tools::value::Thrown> {
    let operations = jav(operations, std::slice::from_ref(value));
    BulkWrite::new(
        &database_name(),
        "BulkWriteTest",
        &operations,
        &PhpArray::new(),
    )
}

/// The constructor refuses `operations` with `message`.
#[track_caller]
fn refuses(operations: &str, message: &str) {
    expect_exception_message(new(operations, &Value::Null), INVALID_ARGUMENT, message);
}

/// The constructor refuses `operations` with each value for `?0`: the
/// message is `Expected $operations[0][name] to have type expected but
/// found "..."`.
#[track_caller]
fn refuses_values(operations: &str, name: &str, expected: &str, values: Vec<Value>) {
    for value in values {
        let message = format!("Expected $operations[0]{name} to have type {expected} but found \"");
        expect_exception_message(new(operations, &value), INVALID_ARGUMENT, &message);
    }
}

#[track_caller]
fn refuses_documents(operations: &str, name: &str) {
    let expected = "\"document\" (array or object)";
    refuses_values(operations, name, expected, invalid_document_values(false));
}

#[track_caller]
fn refuses_upsert(operations: &str, name: &str) {
    refuses_values(
        operations,
        name,
        "\"boolean\"",
        invalid_boolean_values(false),
    );
}

/// The constructor accepts each value for `?0`.
#[track_caller]
fn accepts(operations: &str, values: Vec<Value>) {
    for value in values {
        new(operations, &value).unwrap();
    }
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    for (database, collection) in invalid_database_and_collection_names() {
        let operations = ja("[{'insertOne': [{'x': 1}]}]");
        expect_exception(
            BulkWrite::new(database, collection, &operations, &PhpArray::new()),
            INVALID_ARGUMENT,
        );
    }
}

#[test]
fn testOperationsMustNotBeEmpty() {
    refuses("[]", "$operations is empty");
}

#[test]
fn testOperationsMustBeAList() {
    refuses(
        "{'1': {'insertOne': [{'x': 1}]}}",
        "$operations is not a list",
    );
}

#[test]
fn testMultipleOperationsInOneElement() {
    refuses(
        "[{'insertOne': [{'x': 1}], 'deleteOne': [{'x': 1}]}]",
        "Expected one element in $operation[0], actually: 2",
    );
}

#[test]
fn testEmptyOperation() {
    refuses("[[]]", "Expected one element in $operation[0], actually: 0");
}

#[test]
fn testUnknownOperation() {
    refuses(
        "[{'foo': [{'_id': 1}]}]",
        "Unknown operation type \"foo\" in $operations[0]",
    );
}

#[test]
fn testInsertOneDocumentArgumentMissing() {
    refuses(
        "[{'insertOne': []}]",
        "Missing first argument for $operations[0][\"insertOne\"]",
    );
}

#[test]
fn testInsertOneDocumentArgumentTypeCheck() {
    refuses_documents("[{'insertOne': ['?0']}]", "[\"insertOne\"][0]");
}

#[test]
fn testInsertOneWithCodecRejectsInvalidDocuments() {
    let options = PhpArray::from_iter([("codec", test_document_codec())]);
    let operations = ja("[{'insertOne': [{'x': 1}]}]");
    expect_exception_message(
        BulkWrite::new(&database_name(), "BulkWriteTest", &operations, &options),
        "MongoDB\\Exception\\UnsupportedValueException",
        "Could not encode value of type \"array\".",
    );
}

#[test]
fn testDeleteManyFilterArgumentMissing() {
    refuses(
        "[{'deleteMany': []}]",
        "Missing first argument for $operations[0][\"deleteMany\"]",
    );
}

#[test]
fn testDeleteManyFilterArgumentTypeCheck() {
    refuses_documents("[{'deleteMany': ['?0']}]", "[\"deleteMany\"][0]");
}

#[test]
fn testDeleteManyCollationOptionTypeCheck() {
    refuses_documents(
        "[{'deleteMany': [{'x': 1}, {'collation': '?0'}]}]",
        "[\"deleteMany\"][1][\"collation\"]",
    );
}

#[test]
fn testDeleteOneFilterArgumentMissing() {
    refuses(
        "[{'deleteOne': []}]",
        "Missing first argument for $operations[0][\"deleteOne\"]",
    );
}

#[test]
fn testDeleteOneFilterArgumentTypeCheck() {
    refuses_documents("[{'deleteOne': ['?0']}]", "[\"deleteOne\"][0]");
}

#[test]
fn testDeleteOneCollationOptionTypeCheck() {
    refuses_documents(
        "[{'deleteOne': [{'x': 1}, {'collation': '?0'}]}]",
        "[\"deleteOne\"][1][\"collation\"]",
    );
}

#[test]
fn testReplaceOneFilterArgumentMissing() {
    refuses(
        "[{'replaceOne': []}]",
        "Missing first argument for $operations[0][\"replaceOne\"]",
    );
}

#[test]
fn testReplaceOneFilterArgumentTypeCheck() {
    refuses_documents("[{'replaceOne': ['?0', {'y': 1}]}]", "[\"replaceOne\"][0]");
}

#[test]
fn testReplaceOneReplacementArgument() {
    accepts(
        "[{'replaceOne': [{'x': 1}, '?0']}]",
        replacement_documents(),
    );
}

#[test]
fn testReplaceOneReplacementArgumentMissing() {
    refuses(
        "[{'replaceOne': [{'x': 1}]}]",
        "Missing second argument for $operations[0][\"replaceOne\"]",
    );
}

#[test]
fn testReplaceOneReplacementArgumentTypeCheck() {
    refuses_documents("[{'replaceOne': [{'x': 1}, '?0']}]", "[\"replaceOne\"][1]");
}

#[test]
fn testReplaceOneReplacementArgumentProhibitsUpdateDocument() {
    for replacement in update_documents() {
        expect_exception_message(
            new("[{'replaceOne': [{'x': 1}, '?0']}]", &replacement),
            INVALID_ARGUMENT,
            "First key in $operations[0][\"replaceOne\"][1] is an update operator",
        );
    }
}

#[test]
fn testReplaceOneReplacementArgumentProhibitsUpdatePipeline() {
    let mut pipelines = update_pipelines();
    pipelines.extend(empty_update_pipelines_excluding_array());
    for replacement in pipelines {
        let thrown = expect_exception(
            new("[{'replaceOne': [{'x': 1}, '?0']}]", &replacement),
            INVALID_ARGUMENT,
        );
        let message = thrown.message.to_string_lossy();
        assert!(
            message.contains("$operations[0][\"replaceOne\"][1] is an update pipeline")
                || message.contains(
                    "$operations[0][\"replaceOne\"][1] to have type \"document\" (array or object)"
                ),
            "{message}"
        );
    }
}

#[test]
fn testReplaceOneCollationOptionTypeCheck() {
    refuses_documents(
        "[{'replaceOne': [{'x': 1}, {'y': 1}, {'collation': '?0'}]}]",
        "[\"replaceOne\"][2][\"collation\"]",
    );
}

#[test]
fn testReplaceOneSortOptionTypeCheck() {
    refuses_documents(
        "[{'replaceOne': [{'x': 1}, {'y': 1}, {'sort': '?0'}]}]",
        "[\"replaceOne\"][2][\"sort\"]",
    );
}

#[test]
fn testReplaceOneUpsertOptionTypeCheck() {
    refuses_upsert(
        "[{'replaceOne': [{'x': 1}, {'y': 1}, {'upsert': '?0'}]}]",
        "[\"replaceOne\"][2][\"upsert\"]",
    );
}

#[test]
fn testReplaceOneWithCodecRejectsInvalidDocuments() {
    let options = PhpArray::from_iter([("codec", test_document_codec())]);
    let operations = ja("[{'replaceOne': [{'x': 1}, {'y': 1}]}]");
    expect_exception_message(
        BulkWrite::new(&database_name(), "BulkWriteTest", &operations, &options),
        "MongoDB\\Exception\\UnsupportedValueException",
        "Could not encode value of type \"array\".",
    );
}

#[test]
fn testUpdateManyFilterArgumentMissing() {
    refuses(
        "[{'updateMany': []}]",
        "Missing first argument for $operations[0][\"updateMany\"]",
    );
}

#[test]
fn testUpdateManyFilterArgumentTypeCheck() {
    refuses_documents(
        "[{'updateMany': ['?0', {'$set': {'x': 1}}]}]",
        "[\"updateMany\"][0]",
    );
}

#[test]
fn testUpdateManyUpdateArgument() {
    accepts("[{'updateMany': [{'x': 1}, '?0']}]", update_documents());
    accepts("[{'updateMany': [{'x': 1}, '?0']}]", update_pipelines());
}

#[test]
fn testUpdateManyUpdateArgumentMissing() {
    refuses(
        "[{'updateMany': [{'x': 1}]}]",
        "Missing second argument for $operations[0][\"updateMany\"]",
    );
}

#[test]
fn testUpdateManyUpdateArgumentTypeCheck() {
    document_argument_checks(|update| new("[{'updateMany': [{'x': 1}, '?0']}]", update));
}

#[test]
fn testUpdateManyUpdateArgumentProhibitsReplacementDocumentOrEmptyPipeline() {
    let mut updates = replacement_documents();
    updates.extend(empty_update_pipelines());
    for update in updates {
        expect_exception_message(
            new("[{'updateMany': [{'x': 1}, '?0']}]", &update),
            INVALID_ARGUMENT,
            "Expected update operator(s) or non-empty pipeline for $operations[0][\"updateMany\"][1]",
        );
    }
}

#[test]
fn testUpdateManyArrayFiltersOptionTypeCheck() {
    refuses_values(
        "[{'updateMany': [{'x': 1}, {'$set': {'x': 1}}, {'arrayFilters': '?0'}]}]",
        "[\"updateMany\"][2][\"arrayFilters\"]",
        "\"array\"",
        invalid_array_values(false),
    );
}

#[test]
fn testUpdateManyCollationOptionTypeCheck() {
    refuses_documents(
        "[{'updateMany': [{'x': 1}, {'$set': {'x': 1}}, {'collation': '?0'}]}]",
        "[\"updateMany\"][2][\"collation\"]",
    );
}

#[test]
fn testUpdateManyProhibitsSortOption() {
    refuses(
        "[{'updateMany': [{'x': 1}, {'$set': {'y': 1}}, {'sort': {'z': 1}}]}]",
        "\"sort\" option cannot be used with $operations[0][\"updateMany\"]",
    );
}

#[test]
fn testUpdateManyUpsertOptionTypeCheck() {
    refuses_upsert(
        "[{'updateMany': [{'x': 1}, {'$set': {'x': 1}}, {'upsert': '?0'}]}]",
        "[\"updateMany\"][2][\"upsert\"]",
    );
}

#[test]
fn testUpdateOneFilterArgumentMissing() {
    refuses(
        "[{'updateOne': []}]",
        "Missing first argument for $operations[0][\"updateOne\"]",
    );
}

#[test]
fn testUpdateOneFilterArgumentTypeCheck() {
    refuses_documents(
        "[{'updateOne': ['?0', {'$set': {'x': 1}}]}]",
        "[\"updateOne\"][0]",
    );
}

#[test]
fn testUpdateOneUpdateArgument() {
    accepts("[{'updateOne': [{'x': 1}, '?0']}]", update_documents());
    accepts("[{'updateOne': [{'x': 1}, '?0']}]", update_pipelines());
}

#[test]
fn testUpdateOneUpdateArgumentMissing() {
    refuses(
        "[{'updateOne': [{'x': 1}]}]",
        "Missing second argument for $operations[0][\"updateOne\"]",
    );
}

#[test]
fn testUpdateOneUpdateArgumentTypeCheck() {
    document_argument_checks(|update| new("[{'updateOne': [{'x': 1}, '?0']}]", update));
}

#[test]
fn testUpdateOneUpdateArgumentProhibitsReplacementDocumentOrEmptyPipeline() {
    let mut updates = replacement_documents();
    updates.extend(empty_update_pipelines());
    for update in updates {
        expect_exception_message(
            new("[{'updateOne': [{'x': 1}, '?0']}]", &update),
            INVALID_ARGUMENT,
            "Expected update operator(s) or non-empty pipeline for $operations[0][\"updateOne\"][1]",
        );
    }
}

#[test]
fn testUpdateOneArrayFiltersOptionTypeCheck() {
    refuses_values(
        "[{'updateOne': [{'x': 1}, {'$set': {'x': 1}}, {'arrayFilters': '?0'}]}]",
        "[\"updateOne\"][2][\"arrayFilters\"]",
        "\"array\"",
        invalid_array_values(false),
    );
}

#[test]
fn testUpdateOneCollationOptionTypeCheck() {
    refuses_documents(
        "[{'updateOne': [{'x': 1}, {'$set': {'x': 1}}, {'collation': '?0'}]}]",
        "[\"updateOne\"][2][\"collation\"]",
    );
}

#[test]
fn testUpdateOneSortOptionTypeCheck() {
    refuses_documents(
        "[{'updateOne': [{'x': 1}, {'$set': {'x': 1}}, {'sort': '?0'}]}]",
        "[\"updateOne\"][2][\"sort\"]",
    );
}

#[test]
fn testUpdateOneUpsertOptionTypeCheck() {
    refuses_upsert(
        "[{'updateOne': [{'x': 1}, {'$set': {'x': 1}}, {'upsert': '?0'}]}]",
        "[\"updateOne\"][2][\"upsert\"]",
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("bypassDocumentValidation", invalid_boolean_values(false)),
            ("codec", invalid_document_codec_values()),
            ("ordered", invalid_boolean_values(true)),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| {
            let operations = ja("[{'insertOne': [{'x': 1}]}]");
            BulkWrite::new(&database_name(), "BulkWriteTest", &operations, options)
        },
    );
}
