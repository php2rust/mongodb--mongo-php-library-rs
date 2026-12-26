//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Constraint/MatchesTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::url::hex2bin;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_ext_mongodb::bson::{Binary, Int64};
use php2rs_ext_mongodb::driver::Manager;

use crate::entity_map::{Entity, EntityMap};
use crate::matches::{ExtraRootKeys, Matches, Operators};
use crate::util::{Checked, Stop, uri};

fn empty() -> Value {
    StdClass::object(PhpArray::new())
}

fn bytes(hex: &str) -> Value {
    Value::string(hex2bin(hex.as_bytes()).unwrap())
}

#[track_caller]
fn assert_result(expected: bool, constraint: &Matches<'_>, value: impl Into<Value>, message: &str) {
    let actual = constraint.evaluate(&value.into()).unwrap();
    assert_eq!(expected, actual, "{message}");
}

#[test]
fn testMatchesDocument() {
    let constraint = Matches::new(
        &Value::from(php_array!["x" => 1, "y" => php_array!["a" => 1, "b" => 2]]),
        None,
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1, "y" => 2],
        "Incorrect value",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1, "y" => php_array!["a" => 1, "b" => 2]],
        "Exact match",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1, "y" => php_array!["a" => 1, "b" => 2], "z" => 3],
        "Extra keys in root are permitted",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1, "y" => php_array!["a" => 1, "b" => 2, "c" => 3]],
        "Extra keys in embedded are not permitted",
    );
    assert_result(
        true,
        &constraint,
        php_array!["y" => php_array!["b" => 2, "a" => 1], "x" => 1],
        "Root and embedded key order is not significant",
    );
}

#[test]
fn testStrictNumericComparison() {
    let constraint = Matches::new(&Value::from(php_array!["x" => 1, "y" => 1.0]), None);
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1.0, "y" => 1.0],
        "Float instead of expected int matches",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1, "y" => 1],
        "Int instead of expected float matches",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => "foo", "y" => 1.0],
        "Different type does not match",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => "1.0", "y" => "1"],
        "Numeric strings must not match ints and floats",
    );
}

#[test]
fn testDoNotAllowExtraRootKeys() {
    let constraint = Matches::with_options(
        &Value::from(php_array!["x" => 1]),
        None,
        ExtraRootKeys::Refused,
        Operators::Used,
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1, "y" => 1],
        "Extra keys in root are prohibited",
    );
}

#[test]
fn testDoNotAllowOperators() {
    let constraint = Matches::with_options(
        &Value::from(php_array!["x" => php_array!["$$exists" => true]]),
        None,
        ExtraRootKeys::Allowed,
        Operators::Compared,
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1],
        "Operators are not processed",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["$$exists" => true]],
        "Operators are not processed but compared as-is",
    );
}

#[test]
fn testOperatorExists() {
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$exists" => true]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => "1"],
        "root-level key exists",
    );
    assert_result(false, &constraint, empty(), "root-level key missing");
    assert_result(
        true,
        &constraint,
        php_array!["x" => "1", "y" => 1],
        "root-level key exists (extra key)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["y" => 1],
        "root-level key missing (extra key)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$exists" => false]]),
        None,
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => "1"],
        "root-level key exists",
    );
    assert_result(true, &constraint, empty(), "root-level key missing");
    assert_result(
        false,
        &constraint,
        php_array!["x" => "1", "y" => 1],
        "root-level key exists (extra key)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["y" => 1],
        "root-level key missing (extra key)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["y" => php_array!["$$exists" => true]]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => "1"]],
        "embedded key exists",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => empty()],
        "embedded key missing",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["y" => php_array!["$$exists" => false]]]),
        None,
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "embedded key exists",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => empty()],
        "embedded key missing",
    );
}

#[test]
fn testOperatorType() {
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$type" => "string"]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => "foo"],
        "string matches string type",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1],
        "integer does not match string type",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$type" => php_array!["string", "bool"]]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => "foo"],
        "string matches [string,bool] type",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => true],
        "bool matches [string,bool] type",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1],
        "integer does not match [string,bool] type",
    );
}

#[test]
fn testOperatorMatchesEntity() {
    let entities = EntityMap::default();
    let object = Value::Array(php_array!["y" => 1]);
    entities
        .set("integer", Entity::Value(Value::Int(1)), None)
        .unwrap();
    entities.set("object", Entity::Value(object), None).unwrap();
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$matchesEntity" => "integer"]]),
        Some(&entities),
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1],
        "value matches integer entity (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 2],
        "value does not match integer entity (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "value does not match integer entity (embedded)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$matchesEntity" => "object"]]),
        Some(&entities),
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "value matches object entity (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1],
        "value does not match object entity (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1, "z" => 2]],
        "value does not match object entity (embedded)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["$$matchesEntity" => "object"]),
        Some(&entities),
    );
    assert_result(
        true,
        &constraint,
        php_array!["y" => 1],
        "value matches object entity (root-level)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 2, "y" => 1],
        "value matches object entity (root-level)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1, "z" => 2]],
        "value does not match object entity (root-level)",
    );
}

#[test]
fn testOperatorMatchesHexBytes() {
    let constraint = Matches::new(
        &Value::from(php_array!["$$matchesHexBytes" => "DEADBEEF"]),
        None,
    );
    assert_result(
        true,
        &constraint,
        bytes("DEADBEEF"),
        "value matches hex bytes (root-level)",
    );
    assert_result(
        false,
        &constraint,
        bytes("90ABCDEF"),
        "value does not match hex bytes (root-level)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$matchesHexBytes" => "90ABCDEF"]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => bytes("90ABCDEF")],
        "value matches hex bytes (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => bytes("DEADBEEF")],
        "value does not match hex bytes (embedded)",
    );
}

#[test]
fn testOperatorUnsetOrMatches() {
    let constraint = Matches::new(
        &Value::from(php_array!["$$unsetOrMatches" => php_array!["x" => 1]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        Value::Null,
        "null value is considered unset (root-level)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1],
        "value matches (root-level)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => 1, "y" => 1],
        "value matches (root-level)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 2],
        "value does not match (root-level)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$unsetOrMatches" => php_array!["y" => 1]]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        empty(),
        "missing value is considered unset (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => Value::Null],
        "null value is not considered unset (embedded)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "value matches (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1, "z" => 2]],
        "value does not match (embedded)",
    );
}

#[test]
fn testOperatorUnsetOrMatchesWithNestedOperator() {
    // Nested $$unsetOrMatches is redundant, but should behave the same as if it was omitted
    let constraint = Matches::new(
        &Value::from(
            php_array!["x" => php_array!["$$unsetOrMatches" => php_array!["$$unsetOrMatches" => php_array!["y" => 1]]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        empty(),
        "missing value is considered unset (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => Value::Null],
        "null value is not considered unset (embedded)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "value matches (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1, "z" => 2]],
        "value does not match (embedded)",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["x" => php_array!["$$unsetOrMatches" => php_array!["$$exists" => true]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        empty(),
        "missing value is considered unset (embedded)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => Value::Null],
        "null value is not considered unset (embedded)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "non-null value is not considered unset (embedded)",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["x" => php_array!["$$unsetOrMatches" => php_array!["$$exists" => false]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        empty(),
        "missing value is considered unset (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => Value::Null],
        "null value is not considered unset (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 1]],
        "non-null value is not considered unset (embedded)",
    );
}

#[test]
fn testOperatorSessionLsid() {
    let Some(uri) = uri() else {
        eprintln!("testOperatorSessionLsid: skipped, MONGODB_URI is not set");
        return;
    };
    let manager = Manager::new(Some(&uri), &PhpArray::new()).unwrap();
    let session = manager.start_session(&PhpArray::new()).unwrap();
    let lsid = session.logical_session_id().unwrap();
    let entities = EntityMap::default();
    entities
        .set("session", Entity::Session(session), None)
        .unwrap();
    let wrong = Binary::new("0123456789ABCDEF", Binary::TYPE_UUID.into()).unwrap();
    let wrong = Value::Array(php_array!["id" => wrong.object()]);
    let mut extra = to_array(&lsid);
    extra.insert("y", Value::Int(1));
    let extra = Value::Array(extra);
    let constraint = Matches::new(
        &Value::from(php_array!["$$sessionLsid" => "session"]),
        Some(&entities),
    );
    assert_result(
        true,
        &constraint,
        lsid.clone(),
        "session LSID matches (root-level)",
    );
    assert_result(
        false,
        &constraint,
        wrong.clone(),
        "session LSID does not match (root-level)",
    );
    assert_result(
        false,
        &constraint,
        extra.clone(),
        "session LSID does not match (root-level)",
    );
    assert_result(
        false,
        &constraint,
        1,
        "session LSID does not match (root-level)",
    );
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$sessionLsid" => "session"]]),
        Some(&entities),
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => lsid],
        "session LSID matches (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => wrong],
        "session LSID does not match (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => extra],
        "session LSID does not match (embedded)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => 1],
        "session LSID does not match (embedded)",
    );
}

#[test]
fn testOperatorMatchAsDocument() {
    let constraint = Matches::new(
        &Value::from(php_array!["json" => php_array!["$$matchAsDocument" => php_array!["x" => 1]]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["json" => r#"{"x": 1}"#],
        "JSON document matches",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"x": 2}"#],
        "JSON document does not match",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"x": 1, "y": 2}"#],
        "JSON document cannot contain extra fields",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"x": "1"}"#],
        "Constraint should never consider strings equal to numeric types",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["json" => php_array!["$$matchAsDocument" => php_array!["x" => Int64::new(9_223_372_036_854_775_807).object()]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["json" => r#"{"x": 9223372036854775807}"#],
        "JSON document matches",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"x": "9223372036854775807"}"#],
        "Constraint should never consider strings equal to numeric types",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["json" => php_array!["$$matchAsDocument" => php_array!["x" => 1.0]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["json" => r#"{"x": 1}"#],
        "JSON document matches (flexible numeric comparison)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"x": "1"}"#],
        "JSON document does not match (numeric types are never equal to strings)",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["json" => php_array!["$$matchAsDocument" => php_array!["x" => php_array!["$$exists" => true]]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["json" => r#"{"x": 1}"#],
        "JSON document matches (special operators)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"y": 1}"#],
        "JSON document does not match (special operators)",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["json" => php_array!["$$matchAsDocument" => php_array!["x" => php_array!["$$type" => "objectId"]]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["json" => r#"{"x": {"$oid": "57e193d7a9cc81b4027498b5"}}"#],
        "JSON document matches (extended JSON)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["json" => r#"{"x": {"$numberDecimal": "1234.5"}}"#],
        "JSON document does not match (extended JSON)",
    );
}

#[test]
fn testOperatorMatchAsRoot() {
    let constraint = Matches::new(
        &Value::from(php_array!["x" => php_array!["$$matchAsRoot" => php_array!["y" => 2]]]),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 2, "z" => 3]],
        "Nested document matches (allow extra fields)",
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 2.0, "z" => 3.0]],
        "Nested document matches (flexible numeric comparison)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["y" => 3, "z" => 3]],
        "Nested document does not match",
    );
    let constraint = Matches::new(
        &Value::from(
            php_array!["x" => php_array!["$$matchAsRoot" => php_array!["y" => php_array!["$$exists" => true]]]],
        ),
        None,
    );
    assert_result(
        true,
        &constraint,
        php_array!["x" => php_array!["y" => 2, "z" => 3]],
        "Nested document matches (special operators)",
    );
    assert_result(
        false,
        &constraint,
        php_array!["x" => php_array!["z" => 3]],
        "Nested document matches (special operators)",
    );
}

/// The failure message of `check()`.
fn message(result: Checked) -> String {
    match result {
        Err(Stop::Failure(message)) => message,
        other => panic!("{other:?}"),
    }
}

#[test]
fn testErrorMessages() {
    let cases: Vec<(&str, &str, Value, Value)> = vec![
        (
            "assertEquals: type check (root-level)",
            "bool is not expected type \"string\"",
            "foo".into(),
            true.into(),
        ),
        (
            "assertEquals: type check (embedded)",
            "Field path \"x\": bool is not expected type \"string\"",
            php_array!["x" => "foo"].into(),
            php_array!["x" => true].into(),
        ),
        (
            "assertEquals: comparison failure (root-level)",
            "Failed asserting that two strings are equal.",
            "foo".into(),
            "bar".into(),
        ),
        (
            "assertEquals: comparison failure (embedded)",
            "Field path \"x\": Failed asserting that two strings are equal.",
            php_array!["x" => "foo"].into(),
            php_array!["x" => "bar"].into(),
        ),
        (
            "assertMatchesArray: type check (root-level)",
            "MongoDB\\Model\\BSONDocument is not instance of expected class \"MongoDB\\Model\\BSONArray\"",
            php_array![1, 2, 3].into(),
            php_array!["x" => 1].into(),
        ),
        (
            "assertMatchesArray: type check (embedded)",
            "Field path \"x\": int is not instance of expected class \"MongoDB\\Model\\BSONArray\"",
            php_array!["x" => php_array![1, 2, 3]].into(),
            php_array!["x" => 1].into(),
        ),
        (
            "assertMatchesArray: count check (root-level)",
            "$actual count is 2, expected 3",
            php_array!["x" => php_array![1, 2, 3]].into(),
            php_array!["x" => php_array![1, 2]].into(),
        ),
        (
            "assertMatchesArray: count check (embedded)",
            "Field path \"x\": $actual count is 2, expected 3",
            php_array!["x" => php_array![1, 2, 3]].into(),
            php_array!["x" => php_array![1, 2]].into(),
        ),
        (
            "assertMatchesDocument: type check (root-level)",
            "int is not instance of expected class \"MongoDB\\Model\\BSONDocument\"",
            php_array!["x" => 1].into(),
            1.into(),
        ),
        (
            "assertMatchesDocument: type check (embedded)",
            "Field path \"x\": int is not instance of expected class \"MongoDB\\Model\\BSONDocument\"",
            php_array!["x" => php_array!["y" => 1]].into(),
            php_array!["x" => 1].into(),
        ),
        (
            "assertMatchesDocument: expected key missing (root-level)",
            "$actual does not have expected key \"x\"",
            php_array!["x" => 1].into(),
            empty(),
        ),
        (
            "assertMatchesDocument: expected key missing (embedded)",
            "Field path \"x\": $actual does not have expected key \"y\"",
            php_array!["x" => php_array!["y" => 1]].into(),
            php_array!["x" => empty()].into(),
        ),
        (
            "assertMatchesDocument: unexpected key present (embedded)",
            "Field path \"x\": $actual has unexpected key \"y",
            php_array!["x" => empty()].into(),
            php_array!["x" => php_array!["y" => 1]].into(),
        ),
    ];
    for (name, expected, value, actual) in cases {
        let message = message(Matches::new(&value, None).check(&actual, name));
        assert!(
            message.contains("Failed asserting that expected value matches actual value."),
            "{name}: {message}"
        );
        assert!(message.contains(expected), "{name}: {message}");
    }
}

#[test]
fn testOperatorSyntaxValidation() {
    let entities = EntityMap::default();
    let cases: Vec<(&str, Value, Option<&EntityMap>)> = vec![
        (
            "$$exists requires bool",
            php_array!["x" => php_array!["$$exists" => 1]].into(),
            None,
        ),
        (
            "$$type requires string or string[]",
            php_array!["x" => php_array!["$$type" => 1]].into(),
            None,
        ),
        (
            "$$type requires string or string[]",
            php_array!["x" => php_array!["$$type" => php_array![1]]].into(),
            None,
        ),
        (
            "$$matchesEntity requires EntityMap",
            php_array!["x" => php_array!["$$matchesEntity" => "foo"]].into(),
            None,
        ),
        (
            "$$matchesEntity requires string",
            php_array!["x" => php_array!["$$matchesEntity" => 1]].into(),
            Some(&entities),
        ),
        (
            "$$matchesHexBytes requires string",
            php_array!["$$matchesHexBytes" => 1].into(),
            None,
        ),
        (
            "$$matchesHexBytes requires pairs of hex chars",
            php_array!["$$matchesHexBytes" => "f00"].into(),
            None,
        ),
        (
            "$$sessionLsid requires EntityMap",
            php_array!["x" => php_array!["$$sessionLsid" => "foo"]].into(),
            None,
        ),
        (
            "$$sessionLsid requires string",
            php_array!["x" => php_array!["$$sessionLsid" => 1]].into(),
            Some(&entities),
        ),
        (
            "$$matchAsDocument requires a BSON document",
            php_array!["x" => php_array!["$$matchAsDocument" => "foo"]].into(),
            None,
        ),
    ];
    for (expected, value, entities) in cases {
        let actual = Value::Array(php_array!["x" => 1]);
        let result = Matches::new(&value, entities).evaluate(&actual).map(drop);
        assert_eq!(expected, message(result));
    }
}
