//! Upstream: mongodb/mongodb tests/Operation/CountDocumentsFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::{CountDocuments, InsertMany};

use crate::support::*;

fn count(fixture: &Functional) -> i64 {
    CountDocuments::new(
        &fixture.database,
        &fixture.collection,
        &Value::Array(PhpArray::new()),
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap()
}

#[test]
fn testEmptyCollection() {
    let Some(fixture) = functional("CountDocumentsFunctionalTest.testEmptyCollection") else {
        return;
    };
    assert_eq!(0, count(&fixture));
}

#[test]
fn testNonEmptyCollection() {
    let Some(fixture) = functional("CountDocumentsFunctionalTest.testNonEmptyCollection") else {
        return;
    };
    InsertMany::new(
        &fixture.database,
        &fixture.collection,
        &PhpArray::list([
            Value::Array(php_array!["x" => 1_i64]),
            Value::Array(php_array!["x" => 2_i64]),
            Value::Array(php_array!["y" => 3_i64]),
            Value::Array(php_array!["z" => 4_i64]),
        ]),
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_eq!(4, count(&fixture));
}

#[test]
fn testFilterDocuments() {
    filter_documents_are_sent(
        "CountDocumentsFunctionalTest::testFilterDocuments",
        "pipeline.0.$match",
        |f, filter| {
            CountDocuments::new(&f.database, &f.collection, filter, &PhpArray::new())?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}
