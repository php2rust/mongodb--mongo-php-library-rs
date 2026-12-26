//! Upstream: mongodb/mongodb tests/Operation/InsertOneFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::InsertOneResult;
use php2rs_mongodb_mongodb::operation::InsertOne;

use crate::support::*;

/// `provideDocumentsWithIds()`.
fn documents_with_ids() -> Vec<Value> {
    let id = || php_array!["_id" => 1_i64];
    vec![
        Value::Array(id()),
        object(id()),
        bson_document(id()),
        document(id()),
    ]
}

/// `provideDocumentsWithoutIds()`.
fn documents_without_ids() -> Vec<Value> {
    let x = || php_array!["x" => 1_i64];
    vec![
        Value::Array(x()),
        object(x()),
        bson_document(x()),
        document(x()),
    ]
}

#[test]
fn testInsertOneWithExistingId() {
    for (index, document) in documents_with_ids().into_iter().enumerate() {
        let Some(fixture) = functional(&format!(
            "InsertOneFunctionalTest.testInsertOneWithExistingId{index}"
        )) else {
            return;
        };
        let result = InsertOne::new(
            &fixture.database,
            &fixture.collection,
            &document,
            &PhpArray::new(),
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
        assert!(same(&Value::Int(1), result.inserted_id()));
        assert_same_documents(&[object(php_array!["_id" => 1_i64])], &fixture.find());
    }
}

#[test]
fn testInsertOneWithGeneratedId() {
    for (index, document) in documents_without_ids().into_iter().enumerate() {
        let Some(fixture) = functional(&format!(
            "InsertOneFunctionalTest.testInsertOneWithGeneratedId{index}"
        )) else {
            return;
        };
        let result = InsertOne::new(
            &fixture.database,
            &fixture.collection,
            &document,
            &PhpArray::new(),
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
        assert_instance_of(OBJECT_ID, result.inserted_id());
        let expected = object(php_array!["_id" => result.inserted_id().clone(), "x" => 1_i64]);
        assert_same_documents(&[expected], &fixture.find());
    }
}

fn unacknowledged_insert(test: &str) -> Option<InsertOneResult> {
    let fixture = functional(test)?;
    let result = InsertOne::new(
        &fixture.database,
        &fixture.collection,
        &Value::Array(php_array!["x" => 11_i64]),
        &unacknowledged(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    Some(result)
}

#[test]
fn testUnacknowledgedWriteConcern() {
    if let Some(result) =
        unacknowledged_insert("InsertOneFunctionalTest.testUnacknowledgedWriteConcern")
    {
        assert!(!result.is_acknowledged());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesInsertedCount() {
    if let Some(result) = unacknowledged_insert(
        "InsertOneFunctionalTest.testUnacknowledgedWriteConcernAccessesInsertedCount",
    ) {
        assert_unacknowledged(result.inserted_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesInsertedId() {
    if let Some(result) = unacknowledged_insert(
        "InsertOneFunctionalTest.testUnacknowledgedWriteConcernAccessesInsertedId",
    ) {
        assert_instance_of(OBJECT_ID, result.inserted_id());
    }
}
