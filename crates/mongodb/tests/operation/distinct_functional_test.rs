//! Upstream: mongodb/mongodb tests/Operation/DistinctFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::Distinct;

use crate::support::*;

#[test]
fn testSessionOption() {
    session_option("DistinctFunctionalTest::testSessionOption", |f, options| {
        Distinct::new(&f.database, &f.collection, "x", &j("[]"), options)?.execute(&f.manager)?;
        Ok(())
    });
}

#[test]
fn testDefaultReadConcernIsOmitted() {
    default_read_concern_is_omitted(
        "DistinctFunctionalTest::testDefaultReadConcernIsOmitted",
        |f, options| {
            Distinct::new(&f.database, &f.collection, "x", &j("[]"), options)?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testFilterDocuments() {
    filter_documents_are_sent(
        "DistinctFunctionalTest::testFilterDocuments",
        "query",
        |f, filter| {
            Distinct::new(&f.database, &f.collection, "x", filter, &PhpArray::new())?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testHintOption() {
    let Some(fixture) = functional("DistinctFunctionalTest::testHintOption") else {
        return;
    };
    if fixture.is_older_than(7, 1) {
        return;
    }
    fixture.insert(&[j("{'x': 1}"), j("{'x': 2, 'y': 2}"), j("{'y': 3}")]);
    fixture.create_indexes(vec![
        ja("{'key': {'x': 1}, 'sparse': true, 'name': 'sparse_x'}"),
        ja("{'key': {'y': 1}}"),
    ]);
    let distinct = |field: &str, hint: Value| {
        Distinct::new(
            &fixture.database,
            &fixture.collection,
            field,
            &j("[]"),
            &php_array!["hint" => hint],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap()
    };
    for hint in [j("{'x': 1}"), j("'sparse_x'")] {
        assert_equals(&j("[2]"), &Value::Array(distinct("y", hint)));
    }
    for hint in [j("{'_id': 1}"), j("{'y': 1}"), j("'y_1'")] {
        let values = Value::Array(distinct("x", hint));
        assert!(["[1,2]", "[2,1]"].contains(&json_encode(&values).as_str()));
    }
}

#[test]
fn testTypeMapOption() {
    let Some(fixture) = functional("DistinctFunctionalTest::testTypeMapOption") else {
        return;
    };
    fixture.insert(&[
        jo("{'x': {'foo': 'bar'}}"),
        jo("{'x': 4}"),
        jo("{'x': {'foo': {'foo': 'bar'}}}"),
    ]);
    let nested = |inner: Value| php_array!["foo" => inner];
    let bar = || php_array!["foo" => "bar"];
    let cases = [
        (
            "{'root': 'array', 'document': 'array'}",
            [
                Value::Array(bar()),
                Value::Array(nested(Value::Array(bar()))),
            ],
        ),
        (
            "{'root': 'object', 'document': 'array'}",
            [object(bar()), object(nested(Value::Array(bar())))],
        ),
        (
            "{'root': 'array', 'document': 'stdClass'}",
            [Value::Array(bar()), Value::Array(nested(object(bar())))],
        ),
    ];
    for (type_map, [first, second]) in cases {
        let values = Distinct::new(
            &fixture.database,
            &fixture.collection,
            "x",
            &j("[]"),
            &php_array!["typeMap" => j(type_map)],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
        let mut values: Vec<Value> = values.values().cloned().collect();
        values.sort_by_key(|value| {
            (
                matches!(value, Value::Array(_) | Value::Object(_)),
                json_encode(value),
            )
        });
        assert_equals(
            &Value::Array(PhpArray::list([Value::Int(4), first, second])),
            &Value::Array(PhpArray::list(values)),
        );
    }
}
