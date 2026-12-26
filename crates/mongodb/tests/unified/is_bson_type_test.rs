//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Constraint/IsBsonTypeTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::stream::fopen_with_context;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson::{
    Binary, Decimal128, Document, Int64, Javascript, MaxKey, MinKey, ObjectId, Regex, SERIALIZABLE,
    Timestamp, TypeMap, UtcDateTime,
};
use php2rs_mongodb_mongodb::model::{BsonArray, BsonDocument};

use crate::is_bson_type::IsBsonType;

/// `SerializableArray` and `SerializableObject`: a `Serializable` with the
/// given data.
#[derive(Debug)]
struct Serializable(PhpArray);

impl PhpObject for Serializable {
    fn class(&self) -> &'static str {
        "MongoDB\\Tests\\UnifiedSpecTests\\Constraint\\SerializableObject"
    }

    fn instance_of(&self, class: &str) -> bool {
        class.eq_ignore_ascii_case(SERIALIZABLE) || class.eq_ignore_ascii_case(self.class())
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        name.eq_ignore_ascii_case("bsonSerialize")
            .then(|| Ok(Value::Array(self.0.clone())))
    }
}

const fn array(array: PhpArray) -> Value {
    Value::Array(array)
}

/// `Document::fromJSON($json)->toPHP()->x`.
fn from_json(json: &str) -> Value {
    let document = Document::from_json(json.as_bytes()).unwrap();
    let document = to_array(&document.to_php(&TypeMap::default()).unwrap());
    document.get(&Key::from("x")).unwrap().clone()
}

fn javascript(scope: Option<Value>) -> Value {
    Javascript::new(b"foo = 1;", scope).unwrap().object()
}

fn with_scope() -> Value {
    javascript(Some(array(php_array!["x" => 1])))
}

fn types() -> Vec<(&'static str, Value)> {
    let decimal = || Decimal128::new(b"18446744073709551616").unwrap().object();
    let db_pointer = r#"{ "x": {"$dbPointer": {"$ref": "db.coll", "$id" : { "$oid" : "5a2e78accd485d55b405ac12" }  }} }"#;
    vec![
        ("double", Value::Float(1.4)),
        ("string", Value::from("foo")),
        ("object", StdClass::object(PhpArray::new())),
        ("object", BsonDocument::default().object()),
        ("array", array(php_array!["foo"])),
        ("array", BsonArray::default().object()),
        ("binData", Binary::new("", 0).unwrap().object()),
        ("undefined", from_json(r#"{ "x": {"$undefined": true} }"#)),
        ("objectId", ObjectId::generate().object()),
        ("bool", Value::Bool(true)),
        ("date", UtcDateTime::new(&Value::Int(0)).unwrap().object()),
        ("null", Value::Null),
        ("regex", Regex::new(b".*", b"").unwrap().object()),
        ("dbPointer", from_json(db_pointer)),
        ("javascript", javascript(None)),
        ("symbol", from_json(r#"{ "x": {"$symbol": "test"} }"#)),
        ("javascriptWithScope", with_scope()),
        ("int", Value::Int(1)),
        ("timestamp", Timestamp::new(0, 0).unwrap().object()),
        ("long", Int64::new(1).object()),
        ("long", Value::Int(4_294_967_296)),
        ("decimal", decimal()),
        ("minKey", MinKey.object()),
        ("maxKey", MaxKey.object()),
        ("number", Value::Float(1.4)),
        ("number", decimal()),
        ("number", Value::Int(1)),
        ("number", Int64::new(1).object()),
        ("number", Value::Int(4_294_967_296)),
    ]
}

fn is(name: &str) -> IsBsonType {
    IsBsonType::any_of(&[name]).unwrap()
}

#[track_caller]
fn assert_result(expected: bool, constraint: &IsBsonType, value: &Value, message: &str) {
    assert_eq!(expected, constraint.evaluate(value), "{message}");
}

#[test]
fn testConstraint() {
    for (name, value) in types() {
        assert_result(true, &is(name), &value, name);
    }
}

#[test]
fn testAny() {
    for (name, value) in types() {
        assert_result(true, &IsBsonType::any(), &value, name);
    }
}

#[test]
fn testAnyExcludesStream() {
    let stream = fopen_with_context(b"php://temp", b"w+b", None).unwrap();
    let stream = Value::Resource(stream.unwrap());
    assert_result(
        false,
        &IsBsonType::any(),
        &stream,
        "stream is not a BSON type",
    );
}

#[test]
fn testAnyOf() {
    let constraint = IsBsonType::any_of(&["double", "int"]).unwrap();
    assert_result(true, &constraint, &1.into(), "int is double or int");
    assert_result(true, &constraint, &1.4.into(), "double is double or int");
    assert_result(
        false,
        &constraint,
        &"foo".into(),
        "string is not double or int",
    );
}

#[test]
fn testAnyOfWithNumberAlias() {
    let constraint = IsBsonType::any_of(&["number", "string"]).unwrap();
    assert_result(true, &constraint, &1.into(), "int is number or string");
    assert_result(true, &constraint, &1.4.into(), "double is number or string");
    assert_result(
        true,
        &constraint,
        &"foo".into(),
        "string is number or string",
    );
    assert_result(
        false,
        &constraint,
        &true.into(),
        "bool is not number or string",
    );
}

#[test]
fn testErrorMessage() {
    let message = is("string").check(&1.into()).unwrap_err();
    assert!(message.starts_with("Failed asserting that "), "{message}");
    assert!(
        message.ends_with(" is of BSON type \"string\"."),
        "{message}"
    );
}

#[test]
fn testTypeArray() {
    let constraint = is("array");
    let list = Value::new_object(Serializable(php_array!["foo"]));
    let object = Value::new_object(Serializable(php_array!["x" => 1]));
    let cases = [
        (true, array(PhpArray::new()), "empty array is array"),
        (true, array(php_array!["foo"]), "indexed array is array"),
        (true, BsonArray::default().object(), "BSONArray is array"),
        (true, list, "SerializableArray is array"),
        (false, 1.into(), "integer is not array"),
        (
            false,
            array(php_array!["x" => 1]),
            "associative array is not array",
        ),
        (
            false,
            BsonDocument::default().object(),
            "BSONDocument is not array",
        ),
        (false, object, "SerializableObject is not array"),
    ];
    for (expected, value, message) in cases {
        assert_result(expected, &constraint, &value, message);
    }
}

#[test]
fn testTypeObject() {
    let constraint = is("object");
    let list = Value::new_object(Serializable(php_array!["foo"]));
    let object = Value::new_object(Serializable(php_array!["x" => 1]));
    let cases = [
        (
            true,
            StdClass::object(PhpArray::new()),
            "stdClass is object",
        ),
        (
            true,
            BsonDocument::default().object(),
            "BSONDocument is object",
        ),
        (
            true,
            array(php_array!["x" => 1]),
            "associative array is object",
        ),
        (true, object, "SerializableObject is object"),
        (false, 1.into(), "integer is not object"),
        (false, array(PhpArray::new()), "empty array is not object"),
        (
            false,
            array(php_array!["foo"]),
            "indexed array is not object",
        ),
        (
            false,
            BsonArray::default().object(),
            "BSONArray is not object",
        ),
        (false, list, "SerializableArray is not object"),
        (
            false,
            ObjectId::generate().object(),
            "Type other than Serializable is not object",
        ),
    ];
    for (expected, value, message) in cases {
        assert_result(expected, &constraint, &value, message);
    }
}

#[test]
fn testTypeJavascript() {
    let constraint = is("javascript");
    assert_result(false, &constraint, &1.into(), "integer is not javascript");
    assert_result(
        false,
        &constraint,
        &with_scope(),
        "javascriptWithScope is not javascript",
    );
}

#[test]
fn testTypeJavascriptWithScope() {
    let constraint = is("javascriptWithScope");
    assert_result(
        false,
        &constraint,
        &1.into(),
        "integer is not javascriptWithScope",
    );
    assert_result(
        false,
        &constraint,
        &javascript(None),
        "javascript is not javascriptWithScope",
    );
}
