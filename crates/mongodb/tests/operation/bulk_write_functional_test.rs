//! Upstream: mongodb/mongodb tests/Operation/BulkWriteFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::BulkWriteResult;
use php2rs_mongodb_mongodb::operation::BulkWrite;

use crate::fixtures::{TestObject, test_document_codec};
use crate::support::*;

fn setup(test: &str) -> Option<Functional> {
    functional(&format!("BulkWriteFunctionalTest.{test}"))
}

#[track_caller]
fn execute(fixture: &Functional, operations: &PhpArray, options: &PhpArray) -> BulkWriteResult {
    BulkWrite::new(&fixture.database, &fixture.collection, operations, options)
        .unwrap()
        .execute(&fixture.manager)
        .unwrap()
}

/// The command that `operations` run.
#[track_caller]
fn command(fixture: &Functional, operations: &PhpArray, options: &PhpArray) -> ObservedCommand {
    let mut commands = observe(|| {
        execute(fixture, operations, options);
    });
    commands.remove(0)
}

#[test]
fn testInserts() {
    let Some(fixture) = setup("testInserts") else {
        return;
    };
    let operations = jav(
        "[{'insertOne': [{'_id': 1, 'x': 11}]}, {'insertOne': [{'x': 22}]}, {'insertOne': ['?0']}, {'insertOne': ['?1']}]",
        &[
            jo("{'_id': 'foo', 'x': 33}"),
            bson_document(ja("{'_id': 'bar', 'x': 44}")),
        ],
    );
    let result = execute(&fixture, &operations, &PhpArray::new());
    assert_eq!(4, result.inserted_count().unwrap());
    let ids = Value::Array(result.inserted_ids().clone());
    let id = |index: &str| get(&ids, index).unwrap();
    assert!(same(&Value::Int(1), &id("0")));
    assert_instance_of(OBJECT_ID, &id("1"));
    assert!(same(&Value::from("foo"), &id("2")));
    assert!(same(&Value::from("bar"), &id("3")));
    let expected = [
        j("{'_id': 1, 'x': 11}"),
        jv("{'_id': '?0', 'x': 22}", &[id("1")]),
        j("{'_id': 'foo', 'x': 33}"),
        j("{'_id': 'bar', 'x': 44}"),
    ];
    assert_same_documents(&expected, &fixture.find());
}

#[test]
fn testInsertDocumentEncoding() {
    let Some(fixture) = setup("testInsertDocumentEncoding") else {
        return;
    };
    for text in ["{'_id': 1}", "{'x': 1}"] {
        let documents = [
            j(text),
            jo(text),
            bson_document(ja(text)),
            document(ja(text)),
        ];
        for document in documents {
            fixture.drop_collection(&fixture.collection);
            let operations = jav("[{'insertOne': ['?0']}]", &[document]);
            let mut id = Value::Null;
            let commands = observe(|| {
                let result = execute(&fixture, &operations, &PhpArray::new());
                id = get(&Value::Array(result.inserted_ids().clone()), "0").unwrap();
            });
            let mut expected = php_array!["_id" => id];
            for (key, value) in &ja(text) {
                expected.insert(key.clone(), value.clone());
            }
            assert_equals(&object(expected), &commands[0].at("documents.0").unwrap());
        }
    }
}

#[test]
fn testUpdates() {
    let Some(fixture) = setup("testUpdates") else {
        return;
    };
    fixture.create_fixtures(4);
    let operations = ja("[
        {'updateOne': [{'_id': 2}, {'$inc': {'x': 1}}]},
        {'updateMany': [{'_id': {'$gt': 2}}, {'$inc': {'x': -1}}]},
        {'updateOne': [{'_id': 5}, {'$set': {'x': 55}}, {'upsert': true}]},
        {'updateOne': [{'x': 66}, {'$set': {'x': 66}}, {'upsert': true}]},
        {'updateMany': [{'x': {'$gt': 50}}, {'$inc': {'x': 1}}]}
    ]");
    let result = execute(&fixture, &operations, &PhpArray::new());
    assert_eq!(5, result.matched_count().unwrap());
    assert_eq!(5, result.modified_count().unwrap());
    assert_eq!(2, result.upserted_count().unwrap());
    let ids = Value::Array(result.upserted_ids().unwrap());
    assert!(same(&Value::Int(5), &get(&ids, "2").unwrap()));
    let upserted = get(&ids, "3").unwrap();
    assert_instance_of(OBJECT_ID, &upserted);
    let expected = [
        j("{'_id': 1, 'x': 11}"),
        j("{'_id': 2, 'x': 23}"),
        j("{'_id': 3, 'x': 32}"),
        j("{'_id': 4, 'x': 43}"),
        j("{'_id': 5, 'x': 56}"),
        jv("{'_id': '?0', 'x': 67}", &[upserted]),
    ];
    assert_same_documents(&expected, &fixture.find());
}

#[test]
fn testUpdateFilterDocuments() {
    let Some(fixture) = setup("testUpdateFilterDocuments") else {
        return;
    };
    for (filter, expected) in filter_documents() {
        let operations = jav(
            "[
                {'replaceOne': ['?0', {'x': 1}]},
                {'updateOne': ['?0', {'$set': {'x': 1}}]},
                {'updateMany': ['?0', {'$set': {'x': 1}}]}
            ]",
            &[filter],
        );
        let command = command(&fixture, &operations, &PhpArray::new());
        for index in 0..3 {
            let actual = command.at(&format!("updates.{index}.q")).unwrap();
            assert_equals(&expected, &actual);
        }
    }
}

#[test]
fn testReplacementDocuments() {
    let Some(fixture) = setup("testReplacementDocuments") else {
        return;
    };
    for (index, replacement) in replacement_documents().into_iter().enumerate() {
        let expected = if index < 4 { jo("{'x': 1}") } else { jo("{}") };
        let operations = jav("[{'replaceOne': [{'x': 1}, '?0']}]", &[replacement]);
        let command = command(&fixture, &operations, &PhpArray::new());
        assert_equals(&expected, &command.at("updates.0.u").unwrap());
    }
}

#[test]
fn testUpdateDocuments() {
    let Some(fixture) = setup("testUpdateDocuments") else {
        return;
    };
    let documents = update_documents()
        .into_iter()
        .map(|update| (update, jo("{'$set': {'x': 1}}")));
    let pipelines = update_pipelines()
        .into_iter()
        .map(|update| (update, jo("[{'$set': {'x': 1}}]")));
    for (update, expected) in documents.chain(pipelines) {
        let operations = jav(
            "[{'updateOne': [{'x': 1}, '?0']}, {'updateMany': [{'x': 1}, '?0']}]",
            &[update],
        );
        let command = command(&fixture, &operations, &PhpArray::new());
        assert_equals(&expected, &command.at("updates.0.u").unwrap());
        assert_equals(&expected, &command.at("updates.1.u").unwrap());
    }
}

#[test]
fn testDeletes() {
    let Some(fixture) = setup("testDeletes") else {
        return;
    };
    fixture.create_fixtures(4);
    let operations = ja("[{'deleteOne': [{'_id': 1}]}, {'deleteMany': [{'_id': {'$gt': 2}}]}]");
    let result = execute(&fixture, &operations, &PhpArray::new());
    assert_eq!(3, result.deleted_count().unwrap());
    assert_same_documents(&[j("{'_id': 2, 'x': 22}")], &fixture.find());
}

#[test]
fn testDeleteFilterDocuments() {
    let Some(fixture) = setup("testDeleteFilterDocuments") else {
        return;
    };
    for (filter, expected) in filter_documents() {
        let operations = jav("[{'deleteOne': ['?0']}, {'deleteMany': ['?0']}]", &[filter]);
        let command = command(&fixture, &operations, &PhpArray::new());
        assert_equals(&expected, &command.at("deletes.0.q").unwrap());
        assert_equals(&expected, &command.at("deletes.1.q").unwrap());
    }
}

#[test]
fn testMixedOrderedOperations() {
    let Some(fixture) = setup("testMixedOrderedOperations") else {
        return;
    };
    fixture.create_fixtures(3);
    let operations = ja("[
        {'updateOne': [{'_id': {'$gt': 1}}, {'$inc': {'x': 1}}]},
        {'updateMany': [{'_id': {'$gt': 1}}, {'$inc': {'x': 1}}]},
        {'insertOne': [{'_id': 4, 'x': 44}]},
        {'deleteMany': [{'x': {'$nin': [24, 34]}}]},
        {'replaceOne': [{'_id': 4}, {'_id': 4, 'x': 44}, {'upsert': true}]}
    ]");
    let result = execute(&fixture, &operations, &PhpArray::new());
    assert_eq!(1, result.inserted_count().unwrap());
    let ids = |expected: PhpArray, actual: PhpArray| {
        assert!(same(&Value::Array(expected), &Value::Array(actual)));
    };
    ids(
        PhpArray::from_iter([(2_i64, Value::Int(4))]),
        result.inserted_ids().clone(),
    );
    assert_eq!(3, result.matched_count().unwrap());
    assert_eq!(3, result.modified_count().unwrap());
    assert_eq!(1, result.upserted_count().unwrap());
    ids(
        PhpArray::from_iter([(4_i64, Value::Int(4))]),
        result.upserted_ids().unwrap(),
    );
    assert_eq!(2, result.deleted_count().unwrap());
    let expected = [
        j("{'_id': 2, 'x': 24}"),
        j("{'_id': 3, 'x': 34}"),
        j("{'_id': 4, 'x': 44}"),
    ];
    assert_same_documents(&expected, &fixture.find());
}

/// The result of an unacknowledged write.
fn unacknowledged_result(test: &str) -> Option<BulkWriteResult> {
    let fixture = setup(test)?;
    Some(execute(
        &fixture,
        &ja("[{'insertOne': [{'_id': 1}]}]"),
        &unacknowledged(),
    ))
}

#[test]
fn testUnacknowledgedWriteConcern() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedWriteConcern") {
        assert!(!result.is_acknowledged());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesDeletedCount() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedDeletedCount") {
        assert_unacknowledged(result.deleted_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesInsertCount() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedInsertCount") {
        assert_unacknowledged(result.inserted_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesMatchedCount() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedMatchedCount") {
        assert_unacknowledged(result.matched_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesModifiedCount() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedModifiedCount") {
        assert_unacknowledged(result.modified_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesUpsertedCount() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedUpsertedCount") {
        assert_unacknowledged(result.upserted_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesUpsertedIds() {
    if let Some(result) = unacknowledged_result("testUnacknowledgedUpsertedIds") {
        assert_unacknowledged(result.upserted_ids());
    }
}

#[test]
fn testSessionOption() {
    let Some(fixture) = setup("testSessionOption") else {
        return;
    };
    let command = command(
        &fixture,
        &ja("[{'insertOne': [{'_id': 1}]}]"),
        &php_array!["session" => fixture.session()],
    );
    assert!(command.at("lsid").is_some());
}

#[test]
fn testBypassDocumentValidationSetWhenTrue() {
    let Some(fixture) = setup("testBypassDocumentValidationSetWhenTrue") else {
        return;
    };
    let command = command(
        &fixture,
        &ja("[{'insertOne': [{'_id': 1}]}]"),
        &php_array!["bypassDocumentValidation" => true],
    );
    assert_is_true(command.at("bypassDocumentValidation"));
}

#[test]
fn testBypassDocumentValidationUnsetWhenFalse() {
    let Some(fixture) = setup("testBypassDocumentValidationUnsetWhenFalse") else {
        return;
    };
    let command = command(
        &fixture,
        &ja("[{'insertOne': [{'_id': 1}]}]"),
        &php_array!["bypassDocumentValidation" => false],
    );
    assert!(command.at("bypassDocumentValidation").is_none());
}

#[test]
fn testBulkWriteWithPipelineUpdates() {
    let Some(fixture) = setup("testBulkWriteWithPipelineUpdates") else {
        return;
    };
    fixture.create_fixtures(4);
    let operations = ja("[
        {'updateOne': [{'_id': 2}, [{'$addFields': {'y': 2}}]]},
        {'updateMany': [{'_id': {'$gt': 2}}, [{'$addFields': {'y': '$_id'}}]]}
    ]");
    let result = execute(&fixture, &operations, &PhpArray::new());
    assert_eq!(3, result.matched_count().unwrap());
    assert_eq!(3, result.modified_count().unwrap());
    let expected = [
        j("{'_id': 1, 'x': 11}"),
        j("{'_id': 2, 'x': 22, 'y': 2}"),
        j("{'_id': 3, 'x': 33, 'y': 3}"),
        j("{'_id': 4, 'x': 44, 'y': 4}"),
    ];
    assert_same_documents(&expected, &fixture.find());
}

#[test]
fn testCodecOption() {
    let Some(fixture) = setup("testCodecOption") else {
        return;
    };
    fixture.create_fixtures(3);
    let options = php_array!["codec" => test_document_codec()];
    let operations = jav(
        "[{'insertOne': ['?0']}, {'replaceOne': [{'_id': 3}, '?1']}]",
        &[
            TestObject::fixture(4).object(),
            TestObject::fixture(3).with_foo("baz").object(),
        ],
    );
    let result = execute(&fixture, &operations, &options);
    assert_eq!(1, result.inserted_count().unwrap());
    assert_eq!(1, result.matched_count().unwrap());
    assert_eq!(1, result.modified_count().unwrap());
    // Only the last two documents fit the codec.
    let actual = fixture
        .collection()
        .find(&j("{'_id': {'$gte': 3}}"), &options)
        .unwrap()
        .to_array()
        .unwrap();
    let expected = PhpArray::list([
        TestObject::decoded(3).with_foo("baz").object(),
        TestObject::decoded(4).object(),
    ]);
    assert_equals(
        &Value::Array(expected),
        &Value::Array(PhpArray::list(actual)),
    );
}
