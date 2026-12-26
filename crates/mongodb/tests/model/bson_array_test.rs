//! Upstream: mongodb/mongodb tests/Model/BSONArrayTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::bson::ObjectId;
use php2rs_mongodb_mongodb::model::BsonArray;

use crate::support::*;

#[test]
fn testBsonSerializeReindexesKeys() {
    let data = php_array![0_i64 => "foo", 2_i64 => "bar"];
    let array = BsonArray::new(data.clone());
    assert_eq!(data, array.get_array_copy());
    assert!(same(
        &Value::Array(php_array!["foo", "bar"]),
        &array.bson_serialize()
    ));
}

fn nested() -> PhpArray {
    php_array!["foo", std_class(), php_array!["bar", std_class()]]
}

#[test]
fn testClone() {
    let original = BsonArray::new(php_array![nested(), bson_array(nested())]);
    let clone = original.clone_object().object();
    let array = original.object();
    assert_equals(&array, &clone);
    assert!(!same(&array, &clone));
    assert!(!same(
        &at(&at(&array, 0_i64), 1_i64),
        &at(&at(&clone, 0_i64), 1_i64)
    ));
    assert!(!same(
        &at(&at(&at(&array, 0_i64), 2_i64), 1_i64),
        &at(&at(&at(&clone, 0_i64), 2_i64), 1_i64)
    ));
    assert!(!same(&at(&array, 1_i64), &at(&clone, 1_i64)));
    assert!(!same(
        &at(&at(&array, 1_i64), 1_i64),
        &at(&at(&clone, 1_i64), 1_i64)
    ));
    assert!(!same(
        &at(&at(&at(&array, 1_i64), 2_i64), 1_i64),
        &at(&at(&at(&clone, 1_i64), 2_i64), 1_i64)
    ));
}

#[test]
fn testCloneRespectsUncloneableObjects() {
    let original = BsonArray::new(php_array![
        PhpArray::list([uncloneable()]),
        bson_array(PhpArray::list([uncloneable()])),
    ]);
    let clone = original.clone_object().object();
    let array = original.object();
    assert!(!same(&array, &clone));
    assert!(same(
        &at(&at(&array, 0_i64), 0_i64),
        &at(&at(&clone, 0_i64), 0_i64)
    ));
    assert!(!same(&at(&array, 1_i64), &at(&clone, 1_i64)));
    assert!(same(
        &at(&at(&array, 1_i64), 0_i64),
        &at(&at(&clone, 1_i64), 0_i64)
    ));
}

#[test]
fn testCloneSupportsBSONTypes() {
    let original = BsonArray::new(php_array![
        PhpArray::list([ObjectId::generate().object()]),
        bson_array(PhpArray::list([ObjectId::generate().object()])),
    ]);
    let clone = original.clone_object().object();
    let array = original.object();
    assert!(!same(&array, &clone));
    assert!(!same(&at(&array, 1_i64), &at(&clone, 1_i64)));
}

#[test]
fn testJsonSerialize() {
    let array = BsonArray::new(php_array![
        "foo",
        bson_array(php_array!["foo" => 1_i64, "bar" => 2_i64, "baz" => 3_i64]),
        bson_document(php_array!["foo" => 1_i64, "bar" => 2_i64, "baz" => 3_i64]),
        bson_array(PhpArray::list([bson_array(PhpArray::list([bson_array(
            PhpArray::new()
        )]))])),
    ]);
    assert_eq!(
        r#"["foo",[1,2,3],{"foo":1,"bar":2,"baz":3},[[[]]]]"#,
        json_encode(&array.object())
    );
}

#[test]
fn testJsonSerializeReindexesKeys() {
    let data = php_array![0_i64 => "foo", 2_i64 => "bar"];
    let array = BsonArray::new(data.clone());
    assert_eq!(data, array.get_array_copy());
    assert!(same(
        &Value::Array(php_array!["foo", "bar"]),
        &array.json_serialize()
    ));
}

#[test]
fn testSetState() {
    let data = php_array!["foo", "bar"];
    let array = BsonArray::set_state(data.clone());
    assert_eq!(data, array.get_array_copy());
    let array = array.object();
    assert_eq!(BsonArray::CLASS, array.as_object().unwrap().class());
}
