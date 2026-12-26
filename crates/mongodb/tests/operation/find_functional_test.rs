//! Upstream: mongodb/mongodb tests/Operation/FindFunctionalTest.php

use std::time::{Duration, Instant};

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::BulkWrite;
use php2rs_mongodb_mongodb::operation::Find;

use crate::fixtures::test_document_codec;
use crate::support::*;

fn find(fixture: &Functional, options: &PhpArray) -> Vec<Value> {
    Find::new(
        &fixture.database,
        &fixture.collection,
        &Value::Array(PhpArray::new()),
        options,
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap()
    .to_array()
    .unwrap()
}

#[test]
fn testHintOption() {
    let Some(fixture) = functional("FindFunctionalTest.testHintOption") else {
        return;
    };
    let mut bulk = BulkWrite::new(&PhpArray::new()).unwrap();
    bulk.insert(&Value::Array(php_array!["_id" => 1_i64, "x" => 1_i64]))
        .unwrap();
    bulk.insert(&Value::Array(php_array!["_id" => 2_i64, "x" => 2_i64]))
        .unwrap();
    bulk.insert(&Value::Array(php_array!["_id" => 3_i64, "y" => 3_i64]))
        .unwrap();
    fixture
        .manager
        .execute_bulk_write(&fixture.namespace(), &bulk, &PhpArray::new())
        .unwrap();
    fixture.create_indexes(vec![
        php_array!["key" => php_array!["x" => 1_i64], "sparse" => true, "name" => "sparse_x"],
        php_array!["key" => php_array!["y" => 1_i64]],
    ]);
    let sparse = [
        Value::Array(php_array!["x" => 1_i64]),
        Value::from("sparse_x"),
    ];
    for hint in sparse {
        let expected = Value::Array(PhpArray::list([
            object(php_array!["_id" => 1_i64, "x" => 1_i64]),
            object(php_array!["_id" => 2_i64, "x" => 2_i64]),
        ]));
        let actual = find(&fixture, &php_array!["hint" => hint]);
        assert_equals(&expected, &Value::Array(PhpArray::list(actual)));
    }
    let not_sparse = [
        Value::Array(php_array!["_id" => 1_i64]),
        Value::Array(php_array!["y" => 1_i64]),
        Value::from("y_1"),
    ];
    for hint in not_sparse {
        let expected = Value::Array(PhpArray::list([
            object(php_array!["_id" => 1_i64, "x" => 1_i64]),
            object(php_array!["_id" => 2_i64, "x" => 2_i64]),
            object(php_array!["_id" => 3_i64, "y" => 3_i64]),
        ]));
        let actual = find(&fixture, &php_array!["hint" => hint]);
        assert_equals(&expected, &Value::Array(PhpArray::list(actual)));
    }
}

/// The expected document of an `_id` and its `x` field.
type Expected = fn(i64, PhpArray) -> Value;

#[test]
fn testTypeMapOption() {
    let foo = || php_array!["foo" => "bar"];
    let cases: [(PhpArray, Expected); 3] = [
        (
            php_array!["root" => "array", "document" => "array"],
            |id, foo| Value::Array(php_array!["_id" => id, "x" => foo]),
        ),
        (
            php_array!["root" => "object", "document" => "array"],
            |id, foo| object(php_array!["_id" => id, "x" => foo]),
        ),
        (
            php_array!["root" => "array", "document" => "stdClass"],
            |id, foo| Value::Array(php_array!["_id" => id, "x" => object(foo)]),
        ),
    ];
    for (index, (type_map, expected)) in cases.into_iter().enumerate() {
        let Some(fixture) = functional(&format!("FindFunctionalTest.testTypeMapOption{index}"))
        else {
            return;
        };
        fixture.create_test_objects(3);
        let expected = Value::Array(PhpArray::list((1..=3).map(|id| expected(id, foo()))));
        let actual = find(&fixture, &php_array!["typeMap" => type_map]);
        assert_equals(&expected, &Value::Array(PhpArray::list(actual)));
    }
}

#[test]
fn testSessionOption() {
    session_option("FindFunctionalTest::testSessionOption", |f, options| {
        Find::new(&f.database, &f.collection, &j("[]"), options)?.execute(&f.manager)?;
        Ok(())
    });
}

#[test]
fn testDefaultReadConcernIsOmitted() {
    default_read_concern_is_omitted(
        "FindFunctionalTest::testDefaultReadConcernIsOmitted",
        |f, options| {
            Find::new(&f.database, &f.collection, &j("[]"), options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testFilterDocuments() {
    filter_documents_are_sent(
        "FindFunctionalTest::testFilterDocuments",
        "filter",
        |f, filter| {
            Find::new(&f.database, &f.collection, filter, &PhpArray::new())?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testCodecOption() {
    let Some(fixture) = functional("FindFunctionalTest::testCodecOption") else {
        return;
    };
    fixture.create_test_objects(3);
    let documents = Find::new(
        &fixture.database,
        &fixture.collection,
        &j("[]"),
        &php_array!["codec" => test_document_codec()],
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap()
    .to_array()
    .unwrap();
    assert_decoded(&[1, 2, 3], &documents);
}

#[test]
fn testMaxAwaitTimeMS() {
    let Some(fixture) = functional("FindFunctionalTest::testMaxAwaitTimeMS") else {
        return;
    };
    fixture.create_collection(&ja("{'capped': true, 'max': 100, 'size': 1048576}"));
    fixture.insert(&[j("{'_id': 1}"), j("{'_id': 2}")]);
    let wait = Duration::from_millis(100);
    // Upstream's pivot: the average time of the server's wait.
    let pivot = wait.mul_f64(0.9);
    let cursor = Find::new(
        &fixture.database,
        &fixture.collection,
        &j("[]"),
        &php_array!["cursorType" => Find::TAILABLE_AWAIT, "maxAwaitTimeMS" => 100_i64],
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();

    let start = Instant::now();
    cursor.rewind().unwrap();
    assert!(start.elapsed() < pivot);
    assert_same_document(&j("{'_id': 1}"), &cursor.current().unwrap().unwrap());

    let start = Instant::now();
    cursor.next().unwrap();
    assert!(start.elapsed() < pivot);
    assert_same_document(&j("{'_id': 2}"), &cursor.current().unwrap().unwrap());

    let start = Instant::now();
    cursor.next().unwrap();
    assert!(start.elapsed() > pivot);
    assert!(start.elapsed() < Duration::from_millis(500));
    assert!(!cursor.valid());
}

#[test]
fn testReadPreferenceWithinTransaction() {
    read_in_transaction(
        "FindFunctionalTest::testReadPreferenceWithinTransaction",
        |fixture, options| {
            Find::new(
                &fixture.database,
                &fixture.collection,
                &j("{'_id': {'$lt': 3}}"),
                options,
            )?
            .execute(&fixture.manager)
        },
    );
}
