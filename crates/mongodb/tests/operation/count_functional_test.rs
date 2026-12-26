//! Upstream: mongodb/mongodb tests/Operation/CountFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::{Count, InsertMany};

use crate::support::*;

#[test]
fn testHintOption() {
    let Some(fixture) = functional("CountFunctionalTest.testHintOption") else {
        return;
    };
    InsertMany::new(
        &fixture.database,
        &fixture.collection,
        &PhpArray::list([
            Value::Array(php_array!["x" => 1_i64]),
            Value::Array(php_array!["x" => 2_i64]),
            Value::Array(php_array!["y" => 3_i64]),
        ]),
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    fixture.create_indexes(vec![
        php_array!["key" => php_array!["x" => 1_i64], "sparse" => true, "name" => "sparse_x"],
        php_array!["key" => php_array!["y" => 1_i64]],
    ]);
    let count = |hint: Value| {
        Count::new(
            &fixture.database,
            &fixture.collection,
            &Value::Array(PhpArray::new()),
            &php_array!["hint" => hint],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap()
    };
    for hint in [
        Value::Array(php_array!["x" => 1_i64]),
        Value::from("sparse_x"),
    ] {
        assert_eq!(2, count(hint));
    }
    for hint in [
        Value::Array(php_array!["_id" => 1_i64]),
        Value::Array(php_array!["y" => 1_i64]),
        Value::from("y_1"),
    ] {
        assert_eq!(3, count(hint));
    }
}

#[test]
fn testSessionOption() {
    session_option("CountFunctionalTest::testSessionOption", |f, options| {
        Count::new(&f.database, &f.collection, &j("[]"), options)?.execute(&f.manager)?;
        Ok(())
    });
}

#[test]
fn testDefaultReadConcernIsOmitted() {
    default_read_concern_is_omitted(
        "CountFunctionalTest::testDefaultReadConcernIsOmitted",
        |f, options| {
            Count::new(&f.database, &f.collection, &j("[]"), options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testFilterDocuments() {
    filter_documents_are_sent(
        "CountFunctionalTest::testFilterDocuments",
        "query",
        |f, filter| {
            Count::new(&f.database, &f.collection, filter, &PhpArray::new())?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}
