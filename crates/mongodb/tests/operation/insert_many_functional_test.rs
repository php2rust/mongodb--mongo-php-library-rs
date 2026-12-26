//! Upstream: mongodb/mongodb tests/Operation/InsertManyFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::InsertManyResult;
use php2rs_mongodb_mongodb::operation::InsertMany;

use crate::support::*;

#[test]
fn testInsertMany() {
    let Some(fixture) = functional("InsertManyFunctionalTest.testInsertMany") else {
        return;
    };
    let id = |i: i64| php_array!["_id" => i];
    let x = |i: i64| php_array!["x" => i];
    let documents = PhpArray::list([
        Value::Array(id(1)),
        object(id(2)),
        bson_document(id(3)),
        document(id(4)),
        Value::Array(x(1)),
        object(x(2)),
        bson_document(x(3)),
        document(x(4)),
    ]);
    let result = InsertMany::new(
        &fixture.database,
        &fixture.collection,
        &documents,
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_eq!(8, result.inserted_count().unwrap());
    let ids: Vec<Value> = result.inserted_ids().values().cloned().collect();
    for (index, expected) in [1_i64, 2, 3, 4].into_iter().enumerate() {
        assert!(same(&Value::Int(expected), &ids[index]));
    }
    for id in &ids[4..] {
        assert_instance_of(OBJECT_ID, id);
    }
    let mut expected: Vec<Value> = (1..=4).map(|i| Value::Array(id(i))).collect();
    for (index, id) in ids[4..].iter().enumerate() {
        let x = i64::try_from(index).unwrap() + 1;
        expected.push(Value::Array(php_array!["_id" => id.clone(), "x" => x]));
    }
    assert_same_documents(&expected, &fixture.find());
}

fn unacknowledged_insert(test: &str) -> Option<InsertManyResult> {
    let fixture = functional(test)?;
    let result = InsertMany::new(
        &fixture.database,
        &fixture.collection,
        &PhpArray::list([Value::Array(php_array!["x" => 11_i64])]),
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
        unacknowledged_insert("InsertManyFunctionalTest.testUnacknowledgedWriteConcern")
    {
        assert!(!result.is_acknowledged());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesInsertedCount() {
    if let Some(result) = unacknowledged_insert(
        "InsertManyFunctionalTest.testUnacknowledgedWriteConcernAccessesInsertedCount",
    ) {
        assert_unacknowledged(result.inserted_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesInsertedId() {
    if let Some(result) = unacknowledged_insert(
        "InsertManyFunctionalTest.testUnacknowledgedWriteConcernAccessesInsertedId",
    ) {
        assert_instance_of(OBJECT_ID, result.inserted_ids().values().next().unwrap());
    }
}
