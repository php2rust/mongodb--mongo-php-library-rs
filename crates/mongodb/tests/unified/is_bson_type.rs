//! `MongoDB\Tests\UnifiedSpecTests\Constraint\IsBsonType`.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Constraint/IsBsonType.php

use php2rs_compatibility_tools::value::{Object, Value};
use php2rs_ext_mongodb::bson::{SERIALIZABLE, TYPE};

use crate::util::is_instance;

/// The type names, and the interfaces or classes of the types that have
/// one.
const TYPES: [(&str, Option<&str>); 22] = [
    ("double", None),
    ("string", None),
    ("object", None),
    ("array", None),
    ("binData", Some("BinaryInterface")),
    ("undefined", Some("Undefined")),
    ("objectId", Some("ObjectIdInterface")),
    ("bool", None),
    ("date", Some("UTCDateTimeInterface")),
    ("null", None),
    ("regex", Some("RegexInterface")),
    ("dbPointer", Some("DBPointer")),
    ("javascript", Some("JavascriptInterface")),
    ("symbol", Some("Symbol")),
    ("javascriptWithScope", Some("JavascriptInterface")),
    ("int", None),
    ("timestamp", Some("TimestampInterface")),
    ("long", Some("Int64")),
    ("decimal", Some("Decimal128Interface")),
    ("minKey", Some("MinKeyInterface")),
    ("maxKey", Some("MaxKeyInterface")),
    ("number", None),
];

/// A constraint on the BSON type of a value: one of the types.
#[derive(Debug)]
pub struct IsBsonType(Vec<String>);

impl IsBsonType {
    /// `IsBsonType::any()`.
    pub fn any() -> Self {
        Self(TYPES.iter().map(|(name, _)| (*name).to_owned()).collect())
    }

    /// `IsBsonType::anyOf(...$types)`, or the message for a name that is
    /// not a type.
    pub fn any_of(types: &[&str]) -> Result<Self, String> {
        let unknown = types
            .iter()
            .find(|name| !TYPES.iter().any(|(known, _)| known == *name));
        unknown.map_or_else(
            || Ok(Self(types.iter().map(|&name| name.to_owned()).collect())),
            |name| Err(format!("Type specified <{name}> is not a valid type")),
        )
    }

    /// `evaluate($other, '', true)`.
    pub fn evaluate(&self, value: &Value) -> bool {
        self.0.iter().any(|name| is_type(name, value))
    }

    /// `evaluate($other)`: the message of the failure.
    pub fn check(&self, value: &Value) -> Result<(), String> {
        if self.evaluate(value) {
            return Ok(());
        }
        let types: Vec<String> = self
            .0
            .iter()
            .map(|name| format!("is of BSON type \"{name}\""))
            .collect();
        Err(format!(
            "Failed asserting that {value:?} {}.",
            types.join(" or ")
        ))
    }
}

fn is_type(name: &str, value: &Value) -> bool {
    match name {
        "double" => matches!(value, Value::Float(_)),
        "string" => matches!(value, Value::String(_)),
        "object" => is_object(value),
        "array" => is_array(value),
        "bool" => matches!(value, Value::Bool(_)),
        "null" => value.is_null(),
        "int" => matches!(value, Value::Int(_)),
        "long" => matches!(value, Value::Int(_)) || is_bson(name, value),
        "javascript" => is_bson(name, value) && !has_scope(value),
        "javascriptWithScope" => is_bson(name, value) && has_scope(value),
        "number" => {
            matches!(value, Value::Int(_) | Value::Float(_))
                || is_bson("long", value)
                || is_bson("decimal", value)
        }
        _ => is_bson(name, value),
    }
}

/// Whether the value is an instance of the type's interface.
fn is_bson(name: &str, value: &Value) -> bool {
    TYPES
        .iter()
        .find(|(known, _)| *known == name)
        .and_then(|(_, class)| *class)
        .is_some_and(|class| is_instance(value, &format!("MongoDB\\BSON\\{class}")))
}

fn has_scope(value: &Value) -> bool {
    match value {
        Value::Object(object) => {
            matches!(object.call_method("getScope", &[]), Some(Ok(scope)) if !scope.is_null())
        }
        _ => false,
    }
}

/// `bsonSerialize()` of a `Serializable` object.
pub fn serialized(object: &Object) -> Option<Value> {
    if object.instance_of(SERIALIZABLE) {
        object.call_method("bsonSerialize", &[])?.ok()
    } else {
        None
    }
}

fn is_array(value: &Value) -> bool {
    match value {
        Value::Array(array) => array.is_list(),
        Value::Object(object) => {
            object.class() == "MongoDB\\Model\\BSONArray"
                || serialized(object).is_some_and(|value| is_array(&value))
        }
        _ => false,
    }
}

fn is_object(value: &Value) -> bool {
    match value {
        Value::Array(array) => !array.is_list(),
        Value::Object(object) => {
            object.class() == "MongoDB\\Model\\BSONDocument"
                || serialized(object).map_or_else(
                    || !object.instance_of(TYPE),
                    |serialized| is_object(&serialized),
                )
        }
        _ => false,
    }
}
