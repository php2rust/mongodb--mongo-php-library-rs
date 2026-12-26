//! Upstream: mongodb/mongodb tests/Model/BSONDocumentTest.php

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value, php_array};
use php2rs_ext_mongodb::bson::ObjectId;
use php2rs_mongodb_mongodb::model::{ARRAY_AS_PROPS, BsonDocument};

use crate::support::*;

#[test]
fn testConstructorDefaultsToPropertyAccess() {
    let document = BsonDocument::new(php_array!["foo" => "bar"]);
    assert_eq!(ARRAY_AS_PROPS, document.flags());
    assert!(same(
        &Value::from("bar"),
        &document.property(b"foo").unwrap()
    ));
}

#[test]
fn testConstructorWithStandardObject() {
    let object = object(php_array!["foo" => "bar"]);
    let Value::Object(std_class) = &object else {
        unreachable!()
    };
    let document = BsonDocument::from_std_class(std_class.downcast_ref().expect("a stdClass"));
    assert_equals(&object, &document.bson_serialize());
}

#[test]
fn testBsonSerializeCastsToObject() {
    let data = php_array![0_i64 => "foo", 2_i64 => "bar"];
    let document = BsonDocument::new(data.clone());
    assert_eq!(data, document.get_array_copy());
    assert_equals(&object(data), &document.bson_serialize());
}

fn nested() -> PhpArray {
    php_array![
        "a" => "foo",
        "b" => std_class(),
        "c" => php_array!["bar", std_class()],
    ]
}

#[test]
fn testClone() {
    let original = BsonDocument::new(php_array![
        "a" => nested(),
        "b" => bson_document(nested()),
    ]);
    let clone = original.clone_object().object();
    let document = original.object();
    assert_equals(&document, &clone);
    assert!(!same(&document, &clone));
    assert!(!same(
        &at(&at(&document, "a"), "b"),
        &at(&at(&clone, "a"), "b")
    ));
    assert!(!same(
        &at(&at(&at(&document, "a"), "c"), 1_i64),
        &at(&at(&at(&clone, "a"), "c"), 1_i64)
    ));
    assert!(!same(&at(&document, "b"), &at(&clone, "b")));
    assert!(!same(
        &at(&at(&document, "b"), "b"),
        &at(&at(&clone, "b"), "b")
    ));
    assert!(!same(
        &at(&at(&at(&document, "b"), "c"), 1_i64),
        &at(&at(&at(&clone, "b"), "c"), 1_i64)
    ));
}

#[test]
fn testCloneRespectsUncloneableObjects() {
    let document = BsonDocument::new(php_array![
        "a" => php_array!["a" => uncloneable()],
        "b" => bson_document(php_array!["a" => uncloneable()]),
    ]);
    let clone = document.clone_object().object();
    let document = document.object();
    assert!(!same(&document, &clone));
    assert!(same(
        &at(&at(&document, "a"), "a"),
        &at(&at(&clone, "a"), "a")
    ));
    assert!(!same(&at(&document, "b"), &at(&clone, "b")));
    assert!(same(
        &at(&at(&document, "b"), "a"),
        &at(&at(&clone, "b"), "a")
    ));
}

#[test]
fn testCloneSupportsBSONTypes() {
    let document = BsonDocument::new(php_array![
        "a" => php_array!["a" => ObjectId::generate().object()],
        "b" => bson_document(php_array!["a" => ObjectId::generate().object()]),
    ]);
    let clone = document.clone_object().object();
    let document = document.object();
    assert!(!same(&document, &clone));
    assert!(!same(&at(&document, "b"), &at(&clone, "b")));
}

#[test]
fn testJsonSerialize() {
    let document = BsonDocument::new(php_array![
        "foo" => "bar",
        "array" => bson_array(php_array![1_i64, 2_i64, 3_i64]),
        "object" => bson_document(php_array![1_i64, 2_i64, 3_i64]),
        "nested" => bson_document(PhpArray::list([bson_document(PhpArray::list([bson_document(PhpArray::new())]))])),
    ]);
    assert_eq!(
        r#"{"foo":"bar","array":[1,2,3],"object":{"0":1,"1":2,"2":3},"nested":{"0":{"0":{}}}}"#,
        json_encode(&document.object())
    );
}

#[test]
fn testJsonSerializeCastsToObject() {
    let data = php_array![0_i64 => "foo", 2_i64 => "bar"];
    let document = BsonDocument::new(data.clone());
    assert_eq!(data, document.get_array_copy());
    assert_equals(&object(data), &document.json_serialize());
}

#[test]
fn testSetState() {
    let data = php_array!["foo" => "bar"];
    let document = BsonDocument::set_state(data.clone());
    assert_eq!(data, document.get_array_copy());
    let document = document.object();
    assert_eq!(BsonDocument::CLASS, document.as_object().unwrap().class());
}
