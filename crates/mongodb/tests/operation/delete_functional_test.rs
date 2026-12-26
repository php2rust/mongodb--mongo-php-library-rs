//! Upstream: mongodb/mongodb tests/Operation/DeleteFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::DeleteResult;
use php2rs_mongodb_mongodb::operation::Delete;

use crate::support::*;

fn delete(fixture: &Functional, filter: PhpArray, limit: i64, options: &PhpArray) -> DeleteResult {
    Delete::new(
        &fixture.database,
        &fixture.collection,
        &Value::Array(filter),
        limit,
        options,
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap()
}

#[test]
fn testDeleteOne() {
    let Some(fixture) = functional("DeleteFunctionalTest.testDeleteOne") else {
        return;
    };
    fixture.create_fixtures(3);
    let result = delete(&fixture, php_array!["_id" => 1_i64], 1, &PhpArray::new());
    assert_eq!(1, result.deleted_count().unwrap());
    let expected = [
        Value::Array(php_array!["_id" => 2_i64, "x" => 22_i64]),
        Value::Array(php_array!["_id" => 3_i64, "x" => 33_i64]),
    ];
    assert_same_documents(&expected, &fixture.find());
}

#[test]
fn testDeleteMany() {
    let Some(fixture) = functional("DeleteFunctionalTest.testDeleteMany") else {
        return;
    };
    fixture.create_fixtures(3);
    let result = delete(
        &fixture,
        php_array!["_id" => php_array!["$gt" => 1_i64]],
        0,
        &PhpArray::new(),
    );
    assert_eq!(2, result.deleted_count().unwrap());
    assert_same_documents(
        &[Value::Array(php_array!["_id" => 1_i64, "x" => 11_i64])],
        &fixture.find(),
    );
}

fn unacknowledged_delete(test: &str) -> Option<DeleteResult> {
    let fixture = functional(test)?;
    Some(delete(
        &fixture,
        php_array!["_id" => 1_i64],
        0,
        &unacknowledged(),
    ))
}

#[test]
fn testUnacknowledgedWriteConcern() {
    if let Some(result) =
        unacknowledged_delete("DeleteFunctionalTest.testUnacknowledgedWriteConcern")
    {
        assert!(!result.is_acknowledged());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesDeletedCount() {
    if let Some(result) = unacknowledged_delete(
        "DeleteFunctionalTest.testUnacknowledgedWriteConcernAccessesDeletedCount",
    ) {
        assert_unacknowledged(result.deleted_count());
    }
}

#[test]
fn testSessionOption() {
    session_option("DeleteFunctionalTest::testSessionOption", |f, options| {
        Delete::new(&f.database, &f.collection, &j("[]"), 0, options)?.execute(&f.manager)?;
        Ok(())
    });
}

#[test]
fn testFilterDocuments() {
    filter_documents_are_sent(
        "DeleteFunctionalTest::testFilterDocuments",
        "deletes.0.q",
        |f, filter| {
            Delete::new(&f.database, &f.collection, filter, 1, &PhpArray::new())?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}
