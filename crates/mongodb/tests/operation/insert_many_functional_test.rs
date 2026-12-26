//! Upstream: mongodb/mongodb tests/Operation/InsertManyFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::InsertManyResult;
use php2rs_mongodb_mongodb::operation::InsertMany;

use crate::fixtures::{TestObject, test_document_codec};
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

#[test]
fn testSessionOption() {
    session_option(
        "InsertManyFunctionalTest::testSessionOption",
        |f, options| {
            InsertMany::new(
                &f.database,
                &f.collection,
                &ja("[{'_id': 1}, {'_id': 2}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testBypassDocumentValidationSetWhenTrue() {
    bypass_document_validation(
        "InsertManyFunctionalTest::testBypassDocumentValidationSetWhenTrue",
        true,
        |f, options| {
            InsertMany::new(
                &f.database,
                &f.collection,
                &ja("[{'_id': 1}, {'_id': 2}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testBypassDocumentValidationUnsetWhenFalse() {
    bypass_document_validation(
        "InsertManyFunctionalTest::testBypassDocumentValidationUnsetWhenFalse",
        false,
        |f, options| {
            InsertMany::new(
                &f.database,
                &f.collection,
                &ja("[{'_id': 1}, {'_id': 2}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDocumentEncoding() {
    let Some(fixture) = functional("InsertManyFunctionalTest::testDocumentEncoding") else {
        return;
    };
    let documents = PhpArray::list([
        j("{'_id': 1}"),
        jo("{'_id': 2}"),
        bson_document(ja("{'_id': 3}")),
        document(ja("{'_id': 4}")),
        j("{'x': 1}"),
        jo("{'x': 2}"),
        bson_document(ja("{'x': 3}")),
        document(ja("{'x': 4}")),
    ]);
    let mut ids = PhpArray::new();
    let commands = observe(|| {
        ids = InsertMany::new(
            &fixture.database,
            &fixture.collection,
            &documents,
            &PhpArray::new(),
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap()
        .inserted_ids()
        .clone();
    });
    let expected = ids.values().enumerate().map(|(index, id)| {
        let x = i64::try_from(index).unwrap() - 3;
        object(if x < 1 {
            php_array!["_id" => id.clone()]
        } else {
            php_array!["_id" => id.clone(), "x" => x]
        })
    });
    assert_equals(
        &Value::Array(PhpArray::list(expected)),
        &commands[0].at("documents").unwrap(),
    );
    let given = PhpArray::list(ids.values().take(4).cloned());
    assert_equals(&j("[1, 2, 3, 4]"), &Value::Array(given));
}

#[test]
fn testInsertingWithCodec() {
    let Some(fixture) = functional("InsertManyFunctionalTest::testInsertingWithCodec") else {
        return;
    };
    let commands = observe(|| {
        let result = InsertMany::new(
            &fixture.database,
            &fixture.collection,
            &PhpArray::list([1, 2, 3].map(|id| TestObject::fixture(id).object())),
            &php_array!["codec" => test_document_codec()],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
        assert_equals(
            &j("[1, 2, 3]"),
            &Value::Array(result.inserted_ids().clone()),
        );
    });
    assert_equals(
        &Value::Array(PhpArray::list([1, 2, 3].map(encoded_fixture))),
        &commands[0].at("documents").unwrap(),
    );
}
