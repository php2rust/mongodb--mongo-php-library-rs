//! Upstream: mongodb/mongodb tests/Exception/InvalidArgumentExceptionTest.php tests/Exception/SearchNotSupportedExceptionTest.php tests/Exception/CreateEncryptedCollectionExceptionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::exception;
use php2rs_mongodb_mongodb::operation::DatabaseCommand;

use crate::support::*;

const SEARCH_NOT_SUPPORTED: &str = "MongoDB\\Exception\\SearchNotSupportedException";
const SERVER_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\ServerException";

/// `provideExpectedTypes()`.
#[test]
fn testExpectedTypeFormatting() {
    for (expected_type, text) in [
        (&["array"][..], "type \"array\""),
        (&["array", "integer"], "type \"array\" or \"integer\""),
        (
            &["array", "integer", "object"],
            "type \"array\", \"integer\", or \"object\"",
        ),
    ] {
        let thrown = exception::invalid_type("$arg", &Value::Null, expected_type);
        let message = thrown.message.to_string_lossy();
        assert!(message.contains(text), "{message}");
    }
}

/// The operation succeeds with Atlas Search, or throws a
/// `SearchNotSupportedException`.
#[track_caller]
fn search_operation<T>(result: Result<T, Thrown>) {
    if let Err(thrown) = result {
        assert!(is_a(&thrown.class, SEARCH_NOT_SUPPORTED), "{thrown:?}");
    }
}

fn created(test: &str) -> Option<Functional> {
    let fixture = functional(test)?;
    fixture.create_collection(&PhpArray::new());
    Some(fixture)
}

#[test]
fn testListSearchIndexesNotSupportedException() {
    let test = "SearchNotSupportedExceptionTest::testListSearchIndexesNotSupportedException";
    let Some(fixture) = created(test) else {
        return;
    };
    search_operation(fixture.collection().list_search_indexes(&PhpArray::new()));
}

#[test]
fn testSearchStageNotSupportedException() {
    let test = "SearchNotSupportedExceptionTest::testSearchStageNotSupportedException";
    let Some(fixture) = created(test) else {
        return;
    };
    for pipeline in [
        "[{'$search': {'index': 'default', 'text': {'query': 'test', 'path': 'field'}}}]",
        "[{'$vectorSearch': {'index': 'default', 'queryVector': [0.1, 0.2, 0.3], 'path': 'embedding', 'numCandidates': 5, 'limit': 5}}]",
    ] {
        search_operation(
            fixture
                .collection()
                .aggregate(&ja(pipeline), &PhpArray::new()),
        );
    }
}

#[test]
fn testSearchIndexManagementNotSupportedException() {
    let test = "SearchNotSupportedExceptionTest::testSearchIndexManagementNotSupportedException";
    let Some(fixture) = created(test) else {
        return;
    };
    let collection = fixture.collection();
    let name = "test-search-index";
    search_operation(collection.create_search_index(
        &j("{'mappings': {'dynamic': false}}"),
        &ja("{'name': 'test-search-index'}"),
    ));
    search_operation(collection.update_search_index(
        name,
        &j("{'mappings': {'dynamic': true}}"),
        &PhpArray::new(),
    ));
    search_operation(collection.drop_search_index(name, &PhpArray::new()));
}

#[test]
fn testOtherStageNotFound() {
    let Some(fixture) = created("SearchNotSupportedExceptionTest::testOtherStageNotFound") else {
        return;
    };
    let thrown = expect_exception(
        fixture.collection().aggregate(
            &ja("[{'$searchStageNotExisting': {'text': {'query': 'test', 'path': 'field'}}}]"),
            &PhpArray::new(),
        ),
        SERVER_EXCEPTION,
    );
    assert!(!is_a(&thrown.class, SEARCH_NOT_SUPPORTED));
}

#[test]
fn testOtherCommandNotFound() {
    let Some(fixture) = functional("SearchNotSupportedExceptionTest::testOtherCommandNotFound")
    else {
        return;
    };
    let command = DatabaseCommand::new(
        &fixture.database,
        &j("{'nonExistingCommand': 1}"),
        &PhpArray::new(),
    )
    .unwrap();
    let thrown = expect_exception(command.execute(&fixture.manager), SERVER_EXCEPTION);
    assert!(!exception::is_search_not_supported_error(&thrown));
}

#[test]
fn testGetEncryptedFields() {
    let fields = ja("{'fields': []}");
    let thrown =
        exception::create_encrypted_collection(Thrown::new("Exception", "", 0), fields.clone());
    let actual = thrown.property("encryptedFields").cloned().unwrap();
    assert!(same(&Value::Array(fields), &actual));
}

#[test]
fn testGetPrevious() {
    let previous = Thrown::new("Exception", "previous", 0);
    let thrown = exception::create_encrypted_collection(previous.clone(), ja("{'fields': []}"));
    let actual = thrown.previous.as_deref().unwrap();
    assert_eq!(previous.class, actual.class);
    assert_eq!(previous.message, actual.message);
}
