//! Random arguments for each operator class, with the result of PHP
//! (`oracle/recorders/builder.php`). `BUILDER_VECTORS` names a file with
//! more cases.
//!
//! Upstream: none

use std::{env, fs};

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_ext_mongodb::bson::{Document, Javascript, PackedArray, Timestamp};
use php2rs_mongodb_mongodb::builder::{
    BuilderEncoder, Operator, Optional, Pipeline, Sort, TimeUnit, expression,
};
use php2rs_mongodb_mongodb::codec::Encoder;
use php2rs_mongodb_mongodb::model::BsonArray;

use crate::builder::support::{binary, decimal128, decode, int64, object_id, regex, utc_date_time};

fn field<'a>(array: &'a PhpArray, name: &str) -> Option<&'a Value> {
    array.get(&Key::from(name))
}

fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.to_string_lossy().into_owned(),
        other => panic!("{other:?} is not a string"),
    }
}

const fn array(value: &Value) -> &PhpArray {
    value.as_array().expect("an array")
}

/// The array of a list of `[key, value]` pairs.
fn items(pairs: &Value) -> PhpArray {
    let mut result = PhpArray::new();
    for pair in array(pairs).values() {
        let pair = array(pair);
        let key = pair.get(&Key::from(0)).and_then(Key::from_value);
        let value = pair.get(&Key::from(1)).expect("a value");
        result.insert(key.expect("a key"), described(value));
    }
    result
}

/// The value of a description from the recorder.
fn described(description: &Value) -> Value {
    let Value::Array(description) = description else {
        return description.clone();
    };
    let (kind, value) = description.first().expect("one kind");
    let kind = kind.as_str().expect("a name").to_string_lossy();
    match &*kind {
        "float" => Value::Float(text(value).parse().expect("a float")),
        "enum" => match &*text(value) {
            "Undefined" => Optional::Undefined.into(),
            "Asc" => Sort::Asc.into(),
            "Desc" => Sort::Desc.into(),
            "TextScore" => Sort::TextScore.into(),
            "Day" => TimeUnit::Day.into(),
            "Millisecond" => TimeUnit::Millisecond.into(),
            other => panic!("unknown case {other}"),
        },
        "array" => items(value).into(),
        "object" => StdClass::object(items(value)),
        "path" => {
            let path = match &*text(value) {
                "arrayFieldPath" => expression::array_field_path("x.y"),
                "intFieldPath" => expression::int_field_path("x.y"),
                "stringFieldPath" => expression::string_field_path("x.y"),
                "dateFieldPath" => expression::date_field_path("x.y"),
                "numberFieldPath" => expression::number_field_path("x.y"),
                "objectFieldPath" => expression::object_field_path("x.y"),
                "boolFieldPath" => expression::bool_field_path("x.y"),
                "variable" => expression::variable("v"),
                other => panic!("unknown path {other}"),
            };
            path.expect("a valid path")
        }
        "bson" => bson(&text(value)),
        "pipeline" => Pipeline::new(&items(value)).expect("a valid pipeline"),
        "class" => {
            let arguments = items(field(description, "arguments").expect("arguments"));
            Operator::construct(&text(value), &arguments)
                .expect("an operator class")
                .expect("PHP made this operator")
        }
        other => panic!("unknown kind {other}"),
    }
}

fn bson(name: &str) -> Value {
    match name {
        "Int64" => int64(7),
        "Decimal128" => decimal128("1.5"),
        "ObjectId" => object_id("573a1396f29313caabce4a9a"),
        "Regex" => regex("^a", "i"),
        "Binary" => binary(b"abc", 0),
        "UTCDateTime" => utc_date_time(1000),
        "Javascript" => Javascript::new(b"f()", None).expect("code").object(),
        "Timestamp" => Value::new_object(Timestamp::new(1, 2).expect("a timestamp")),
        "Document" => {
            let mut fields = PhpArray::new();
            fields.insert("a", Value::Int(1));
            Document::from_php(&fields.into())
                .expect("a document")
                .object()
        }
        "PackedArray" => PackedArray::from_php(&PhpArray::list(["$a".into(), Value::Int(2)]))
            .expect("a list")
            .object(),
        "BSONArray" => {
            Value::new_object(BsonArray::new(PhpArray::list(["$a".into(), "$b".into()])))
        }
        other => panic!("unknown class {other}"),
    }
}

/// The class and the message of an exception, or the JSON of the document.
fn result(class: &str, arguments: &Value) -> Result<Value, (String, String)> {
    Operator::construct(class, &items(arguments))
        .expect("an operator class")
        .and_then(|operator| BuilderEncoder::new().encode(&operator))
        .and_then(|encoded| {
            let mut root = PhpArray::new();
            root.insert("root", encoded);
            Document::from_php(&root.into())
        })
        .map(|document| decode(&document.to_canonical_extended_json()))
        .map_err(|thrown| {
            (
                thrown.class.clone(),
                thrown.message.to_string_lossy().into_owned(),
            )
        })
}

#[test]
fn recorded_operators() {
    let more = env::var("BUILDER_VECTORS").ok();
    let json = more.map_or_else(
        || include_str!("../data/builder/recorded.json").to_owned(),
        |path| fs::read_to_string(path).expect("the file with the cases"),
    );
    let mut failures = Vec::new();
    let cases = decode(&json);
    for case in array(&cases).values() {
        let case = array(case);
        let class = text(field(case, "class").expect("a class"));
        let actual = result(&class, field(case, "arguments").expect("arguments"));
        let expected = field(case, "json").map_or_else(
            || {
                Err((
                    text(field(case, "exception").expect("an exception")),
                    text(field(case, "message").expect("a message")),
                ))
            },
            |json| Ok(decode(&text(json))),
        );
        if actual != expected {
            failures.push(format!("{case:?}\n   got {actual:?}\n   not {expected:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        array(&cases).len(),
        failures[..failures.len().min(10)].join("\n")
    );
}
