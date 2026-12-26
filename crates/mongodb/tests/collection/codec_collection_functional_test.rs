//! Upstream: mongodb/mongodb tests/Collection/CodecCollectionFunctionalTest.php

use std::fmt::Debug;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::Document;
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::operation::FindOneAndReplace;

use crate::fixtures::{TestObject, test_document_codec};
use crate::support::*;

/// A collection with `TestDocumentCodec` and `n` fixtures.
fn set_up(test: &str, n: i64) -> Option<Collection> {
    let fixture = functional(&format!("CodecCollectionFunctionalTest::{test}"))?;
    if n > 0 {
        fixture.create_test_objects(n);
    }
    let options = php_array!["codec" => test_document_codec()];
    Some(fixture.collection().with_options(&options).unwrap())
}

/// The options of the data providers, each with the result that they give
/// for the `BSONDocument` or the decoded `TestObject` of a document.
type Expected = fn(Value, TestObject) -> Value;

fn cases() -> [(PhpArray, Expected); 3] {
    [
        // Default codec
        (PhpArray::new(), |_, object| object.object()),
        // No codec
        (ja("{'codec': null}"), |document, _| document),
        // BSON type map
        (ja("{'typeMap': {'root': 'bson'}}"), |document, _| {
            Document::from_php(&document).unwrap().object()
        }),
    ]
}

fn bson_document_x(foo: &str) -> Value {
    bson_document(php_array!["foo" => foo])
}

/// `createFixtureResult($id)`.
fn fixture_result(id: i64) -> Value {
    bson_document(php_array!["_id" => id, "x" => bson_document_x("bar")])
}

/// `createObjectFixtureResult($id)`: a `TestObject` that no codec encoded,
/// with the `_id` that the insert or the replacement gave.
fn object_result(object_id: Value, id: i64, foo: &str) -> Value {
    bson_document(php_array![
        "_id" => object_id,
        "id" => id,
        "x" => bson_document_x(foo),
        "decoded" => false,
    ])
}

fn list(values: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(PhpArray::list(values))
}

#[track_caller]
fn assert_found(expected: Vec<Value>, collection: &Collection, options: &PhpArray) {
    let documents = collection.find(&j("[]"), options).unwrap();
    assert_equals(&list(expected), &list(documents.to_array().unwrap()));
}

/// `InvalidArgumentException::cannotCombineCodecAndTypeMap()`.
#[track_caller]
fn cannot_combine<T: Debug>(
    test: &str,
    operation: impl FnOnce(&Collection, &PhpArray) -> Result<T, Thrown>,
) {
    if let Some(collection) = set_up(test, 0) {
        let options = php_array![
            "codec" => test_document_codec(),
            "typeMap" => j("{'root': 'array', 'document': 'array'}"),
        ];
        expect_exception_message(
            operation(&collection, &options),
            INVALID_ARGUMENT,
            "Cannot provide both \"codec\" and \"typeMap\" options",
        );
    }
}

fn after_first() -> PhpArray {
    ja("[{'$match': {'_id': {'$gt': 1}}}]")
}

#[test]
fn testAggregate() {
    let Some(collection) = set_up("testAggregate", 3) else {
        return;
    };
    for (options, expected) in cases() {
        let cursor = collection.aggregate(&after_first(), &options).unwrap();
        let expected = [2, 3].map(|id| expected(fixture_result(id), TestObject::decoded(id)));
        assert_equals(&list(expected), &list(cursor.to_array().unwrap()));
    }
}

#[test]
fn testAggregateWithCodecAndTypemap() {
    cannot_combine("testAggregateWithCodecAndTypemap", |collection, options| {
        collection.aggregate(&after_first(), options)
    });
}

#[test]
fn testBulkWrite() {
    for (options, expected) in cases() {
        let Some(collection) = set_up("testBulkWrite", 3) else {
            return;
        };
        let replacement = TestObject::fixture(3).with_foo("baz").object();
        let operations = jav(
            "[{'insertOne': ['?0']}, {'replaceOne': [{'_id': 3}, '?1']}]",
            &[TestObject::fixture(4).object(), replacement],
        );
        let result = collection.bulk_write(&operations, &options).unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
        assert_eq!(1, result.matched_count().unwrap());
        assert_eq!(1, result.modified_count().unwrap());
        let inserted_id = result.inserted_ids().values().next().unwrap().clone();
        assert_found(
            vec![
                expected(fixture_result(1), TestObject::decoded(1)),
                expected(fixture_result(2), TestObject::decoded(2)),
                expected(
                    object_result(Value::Int(3), 3, "baz"),
                    TestObject::decoded(3).with_foo("baz"),
                ),
                expected(object_result(inserted_id, 4, "bar"), TestObject::decoded(4)),
            ],
            &collection,
            &options,
        );
    }
}

/// `provideFindOneAndModifyOptions()` and `provideFindOneOptions()`: the
/// first fixture as `operation` returns it.
fn returns_first(test: &str, operation: impl Fn(&Collection, &PhpArray) -> Result<Value, Thrown>) {
    for (options, expected) in cases() {
        let Some(collection) = set_up(test, 1) else {
            return;
        };
        assert_equals(
            &expected(fixture_result(1), TestObject::decoded(1)),
            &operation(&collection, &options).unwrap(),
        );
    }
}

fn first() -> Value {
    j("{'_id': 1}")
}

fn set_baz() -> Value {
    j("{'$set': {'x.foo': 'baz'}}")
}

#[test]
fn testFindOneAndDelete() {
    returns_first("testFindOneAndDelete", |collection, options| {
        collection.find_one_and_delete(&first(), options)
    });
}

#[test]
fn testFindOneAndDeleteWithCodecAndTypemap() {
    let test = "testFindOneAndDeleteWithCodecAndTypemap";
    cannot_combine(test, |collection, options| {
        collection.find_one_and_delete(&first(), options)
    });
}

#[test]
fn testFindOneAndUpdate() {
    returns_first("testFindOneAndUpdate", |collection, options| {
        collection.find_one_and_update(&first(), &set_baz(), options)
    });
}

#[test]
fn testFindOneAndUpdateWithCodecAndTypemap() {
    let test = "testFindOneAndUpdateWithCodecAndTypemap";
    cannot_combine(test, |collection, options| {
        collection.find_one_and_update(&first(), &set_baz(), options)
    });
}

#[test]
fn testFindOneAndReplace() {
    for (options, expected) in cases() {
        let Some(collection) = set_up("testFindOneAndReplace", 1) else {
            return;
        };
        let after = Value::Int(FindOneAndReplace::RETURN_DOCUMENT_AFTER);
        let result = collection
            .find_one_and_replace(
                &first(),
                &TestObject::fixture(1).with_foo("baz").object(),
                &with(&options, "returnDocument", after),
            )
            .unwrap();
        assert_equals(
            &expected(
                object_result(Value::Int(1), 1, "baz"),
                TestObject::decoded(1).with_foo("baz"),
            ),
            &result,
        );
    }
}

#[test]
fn testFindOneAndReplaceWithCodecAndTypemap() {
    let test = "testFindOneAndReplaceWithCodecAndTypemap";
    cannot_combine(test, |collection, options| {
        let replacement = TestObject::fixture(1).object();
        collection.find_one_and_replace(&first(), &replacement, options)
    });
}

#[test]
fn testFind() {
    let Some(collection) = set_up("testFind", 3) else {
        return;
    };
    for (options, expected) in cases() {
        let expected = (1..=3).map(|id| expected(fixture_result(id), TestObject::decoded(id)));
        assert_found(expected.collect(), &collection, &options);
    }
}

#[test]
fn testFindWithCodecAndTypemap() {
    cannot_combine("testFindWithCodecAndTypemap", |collection, options| {
        collection.find(&j("[]"), options)
    });
}

#[test]
fn testFindOne() {
    returns_first("testFindOne", |collection, options| {
        collection.find_one(&j("[]"), options)
    });
}

#[test]
fn testFindOneWithCodecAndTypemap() {
    cannot_combine("testFindOneWithCodecAndTypemap", |collection, options| {
        collection.find_one(&j("[]"), options)
    });
}

#[test]
fn testInsertMany() {
    for (options, expected) in cases() {
        let Some(collection) = set_up("testInsertMany", 0) else {
            return;
        };
        let documents = PhpArray::list((1..=3).map(|id| TestObject::fixture(id).object()));
        let result = collection.insert_many(&documents, &options).unwrap();
        assert_eq!(3, result.inserted_count().unwrap());
        let expected = (1..=3)
            .zip(result.inserted_ids().values())
            .map(|(id, inserted)| {
                expected(
                    object_result(inserted.clone(), id, "bar"),
                    TestObject::decoded(id),
                )
            });
        assert_found(expected.collect(), &collection, &options);
    }
}

#[test]
fn testInsertOne() {
    for (options, expected) in cases() {
        let Some(collection) = set_up("testInsertOne", 0) else {
            return;
        };
        let result = collection
            .insert_one(&TestObject::fixture(1).object(), &options)
            .unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
        let inserted = object_result(result.inserted_id().clone(), 1, "bar");
        assert_equals(
            &expected(inserted, TestObject::decoded(1)),
            &collection.find_one(&j("[]"), &options).unwrap(),
        );
    }
}

#[test]
fn testReplaceOne() {
    for (options, expected) in cases() {
        let Some(collection) = set_up("testReplaceOne", 1) else {
            return;
        };
        let replacement = TestObject::fixture(1).with_foo("baz").object();
        let result = collection
            .replace_one(&first(), &replacement, &options)
            .unwrap();
        assert_eq!(1, result.matched_count().unwrap());
        assert_eq!(1, result.modified_count().unwrap());
        assert_equals(
            &expected(
                object_result(Value::Int(1), 1, "baz"),
                TestObject::decoded(1).with_foo("baz"),
            ),
            &collection.find_one(&j("[]"), &options).unwrap(),
        );
    }
}

#[test]
fn testReplaceOneWithCodecAndTypemap() {
    cannot_combine(
        "testReplaceOneWithCodecAndTypemap",
        |collection, options| collection.replace_one(&first(), &j("{'foo': 'bar'}"), options),
    );
}
