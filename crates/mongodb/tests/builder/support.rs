//! The assertions of the builder tests, and short functions for the BSON
//! values that they use.
//!
//! Upstream: mongodb/mongodb tests/Builder/PipelineTestCase.php tests/Builder/UpdateTestCase.php
//! Upstream: mongodb/mongodb tests/Builder/Accumulator/Pipelines.php tests/Builder/Expression/Pipelines.php
//! Upstream: mongodb/mongodb tests/Builder/Query/Pipelines.php tests/Builder/Search/Pipelines.php
//! Upstream: mongodb/mongodb tests/Builder/Stage/Pipelines.php tests/Builder/Update/Pipelines.php

use std::fmt::Debug;

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::datetime::{DateTimeImmutable, TimeZone};
use php2rs_compatibility_tools::value::json::{self, JsonError};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson::{Binary, Decimal128, Document, Int64, ObjectId, Regex, UtcDateTime};
use php2rs_mongodb_mongodb::builder::BuilderEncoder;
use php2rs_mongodb_mongodb::codec::Encoder;
use php2rs_mongodb_mongodb::exception;

pub use crate::support::object;

/// The expected pipelines of a family: the cases of upstream's `Pipelines`
/// enum.
fn pipelines(family: &str) -> &'static str {
    match family {
        "accumulator" => include_str!("../data/builder/accumulator.json"),
        "expression" => include_str!("../data/builder/expression.json"),
        "query" => include_str!("../data/builder/query.json"),
        "search" => include_str!("../data/builder/search.json"),
        "stage" => include_str!("../data/builder/stage.json"),
        "update" => include_str!("../data/builder/update.json"),
        _ => panic!("no pipelines for {family}"),
    }
}

/// `json_decode($json, true)`.
pub fn decode(json: &str) -> Value {
    let decoded: Result<Value, JsonError> = json::decode_assoc(json.as_bytes(), 512, false);
    decoded.expect("the JSON is valid")
}

/// The value with the keys of each document in order, as
/// `assertJsonStringEqualsJsonString()` compares documents.
fn sorted(value: &Value) -> Value {
    let Value::Array(array) = value else {
        return value.clone();
    };
    let mut entries: Vec<(Key, Value)> = array
        .iter()
        .map(|(key, value)| (key.clone(), sorted(value)))
        .collect();
    if !array.is_list() {
        entries.sort_by(|(a, _), (b, _)| a.bytes().cmp(&b.bytes()));
    }
    let mut result = PhpArray::new();
    for (key, value) in entries {
        result.insert(key, value);
    }
    Value::Array(result)
}

fn expected(family: &str, case: &str) -> PhpArray {
    let Value::Array(all) = decode(pipelines(family)) else {
        panic!("{family}.json is not a document");
    };
    match all.get(&Key::from(case)) {
        Some(Value::Array(pipeline)) => pipeline.clone(),
        _ => panic!("no case {case} in {family}.json"),
    }
}

/// The value as BSON, as canonical extended JSON.
pub fn canonical(value: Value) -> Result<Value, Thrown> {
    let document = Document::from_php(&Value::Array(php_array!["root" => value]))?;
    let decoded = decode(&document.to_canonical_extended_json());
    let Value::Array(root) = decoded else {
        panic!("a document is a JSON object");
    };
    Ok(sorted(
        root.get(&Key::from("root")).expect("the only field"),
    ))
}

/// `assertSamePipeline($expectedJson, $pipeline)`.
pub fn assert_same_pipeline(family: &str, case: &str, pipeline: &Value) -> Result<(), Thrown> {
    let actual = canonical(BuilderEncoder::new().encode(pipeline)?)?;
    assert_eq!(actual, sorted(&Value::Array(expected(family, case))));
    Ok(())
}

/// `assertSameUpdate($expectedJson, $update)`.
pub fn assert_same_update(family: &str, case: &str, update: &Value) -> Result<(), Thrown> {
    let actual = canonical(BuilderEncoder::new().encode(update)?)?;
    let expected = expected(family, case);
    let expected = expected.get(&Key::from("update")).expect("an update");
    assert_eq!(actual, sorted(expected));
    Ok(())
}

/// The call throws a library `InvalidArgumentException` whose message
/// contains `message`.
pub fn assert_invalid_argument<T: Debug>(result: Result<T, Thrown>, message: &str) {
    let thrown = result.expect_err("an exception");
    assert_eq!(thrown.class, exception::INVALID_ARGUMENT_EXCEPTION);
    let actual = thrown.message.to_string_lossy();
    assert!(actual.contains(message), "{actual}");
}

/// `new UTCDateTime($milliseconds)`.
pub fn utc_date_time(milliseconds: i64) -> Value {
    Value::new_object(UtcDateTime::from_millis(milliseconds))
}

/// `new DateTimeImmutable("@$timestamp")`.
pub fn date_time(timestamp: i64) -> Value {
    Value::new_object(DateTimeImmutable::from_timestamp(
        timestamp,
        0,
        TimeZone::Utc,
    ))
}

/// `new ObjectId($id)`.
pub fn object_id(id: &str) -> Value {
    ObjectId::parse(id.as_bytes()).expect("a valid id").object()
}

/// `new Decimal128($value)`.
pub fn decimal128(value: &str) -> Value {
    Value::new_object(Decimal128::new(value.as_bytes()).expect("a valid decimal"))
}

/// `new Int64($value)`.
pub fn int64(value: i64) -> Value {
    Int64::new(value).object()
}

/// `new Regex($pattern, $flags)`.
pub fn regex(pattern: &str, flags: &str) -> Value {
    Value::new_object(Regex::new(pattern.as_bytes(), flags.as_bytes()).expect("a valid regex"))
}

/// `new Binary($data, $type)`.
pub fn binary(data: &[u8], subtype: i64) -> Value {
    Binary::new(data, subtype).expect("valid data").object()
}

/// `Document::fromPHP($value)`.
pub fn document(value: &Value) -> Value {
    Document::from_php(value).expect("a document").object()
}

/// `$this->createStub($interface)`.
#[derive(Debug)]
struct Stub(&'static str);

impl PhpObject for Stub {
    fn class(&self) -> &'static str {
        "Stub"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == self.0
    }
}

/// `$this->createStub($interface)`.
pub fn stub(interface: &'static str) -> Value {
    Value::new_object(Stub(interface))
}
