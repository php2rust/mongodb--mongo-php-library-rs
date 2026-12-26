//! `MongoDB\Tests\UnifiedSpecTests\Constraint\Matches`: compares a value
//! with an expected value that can have operators.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Constraint/Matches.php tests/Comparator/StrictNumericComparator.php

use std::any::Any;
use std::fmt;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::url::hex2bin;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_ext_mongodb::bson::{Document, Int64, PackedArray, TYPE, TypeMap};

use crate::entity_map::EntityMap;
use crate::is_bson_type::{IsBsonType, serialized};
use crate::util::{Checked, Stop, fail, string_key};

const ARRAY: &str = "MongoDB\\Model\\BSONArray";
const DOCUMENT: &str = "MongoDB\\Model\\BSONDocument";

/// A value for comparison (`Matches::prepare()`): arrays and objects are
/// `BSONArray` and `BSONDocument`.
#[derive(Debug, Clone)]
enum Node {
    Array(Vec<Self>),
    Document(Vec<(String, Self)>),
    Scalar(Value),
}

/// The value of an object that has another form: a `Document`, a
/// `PackedArray` or a `Serializable`.
fn decoded(object: &Object) -> Option<Value> {
    let inner: &dyn Any = &**object;
    if let Some(document) = inner.downcast_ref::<Document>() {
        return document.to_php(&TypeMap::default()).ok();
    }
    inner.downcast_ref::<PackedArray>().map_or_else(
        || serialized(object),
        |array| array.to_php(&TypeMap::default()).ok(),
    )
}

impl Node {
    fn new(value: &Value) -> Self {
        match value {
            Value::Array(array) if array.is_list() => {
                Self::Array(array.values().map(Self::new).collect())
            }
            Value::Array(array) => Self::document(array),
            Value::Object(object) => match decoded(object) {
                Some(value) => Self::new(&value),
                None if object.instance_of(TYPE) => Self::Scalar(value.clone()),
                None => Self::document(&to_array(value)),
            },
            _ => Self::Scalar(value.clone()),
        }
    }

    fn document(fields: &PhpArray) -> Self {
        Self::Document(
            fields
                .into_iter()
                .map(|(key, value)| (string_key(key), Self::new(value)))
                .collect(),
        )
    }

    /// `get_debug_type()`.
    fn debug_type(&self) -> String {
        match self {
            Self::Array(_) => ARRAY.to_owned(),
            Self::Document(_) => DOCUMENT.to_owned(),
            Self::Scalar(value) => value.debug_type(),
        }
    }

    /// The name and the operand of an operator document.
    fn operator(&self) -> Option<(&str, &Self)> {
        match self {
            Self::Document(fields) => match fields.as_slice() {
                [(name, operand)] if name.starts_with("$$") => Some((name, operand)),
                _ => None,
            },
            _ => None,
        }
    }

    fn string(&self) -> Option<String> {
        match self {
            Self::Scalar(Value::String(text)) => Some(text.to_string_lossy().into_owned()),
            _ => None,
        }
    }

    fn number(&self) -> Option<Number> {
        match self {
            Self::Scalar(value) => Number::new(value),
            _ => None,
        }
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Array(values) => {
                write!(f, "[")?;
                for value in values {
                    write!(f, "{value}, ")?;
                }
                write!(f, "]")
            }
            Self::Document(fields) => {
                write!(f, "{{")?;
                for (name, value) in fields {
                    write!(f, "{name}: {value}, ")?;
                }
                write!(f, "}}")
            }
            Self::Scalar(value) => write!(f, "{value:?}"),
        }
    }
}

/// An `int`, a `float` or an `Int64`.
#[derive(Debug, Clone, Copy)]
enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    fn new(value: &Value) -> Option<Self> {
        match value {
            Value::Int(value) => Some(Self::Int(*value)),
            Value::Float(value) => Some(Self::Float(*value)),
            Value::Object(object) => {
                let inner: &dyn Any = &**object;
                inner
                    .downcast_ref::<Int64>()
                    .map(|value| Self::Int(value.value()))
            }
            _ => None,
        }
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "PHP compares an int and a float as floats"
    )]
    const fn float(self) -> f64 {
        match self {
            Self::Int(value) => value as f64,
            Self::Float(value) => value,
        }
    }

    fn at_most(self, limit: Self) -> bool {
        match (self, limit) {
            (Self::Int(value), Self::Int(limit)) => value <= limit,
            _ => self.float() <= limit.float(),
        }
    }

    fn equals(self, other: Self) -> bool {
        self.at_most(other) && other.at_most(self)
    }
}

/// Why a value does not match.
#[derive(Debug)]
enum Failure {
    /// The value is different.
    Mismatch(String),
    /// The expected value is not correct (a failed assertion of the
    /// constraint itself).
    Invalid(Stop),
}

type Matched = Result<(), Failure>;

fn mismatch(path: &str, message: impl fmt::Display) -> Matched {
    Err(Failure::Mismatch(if path.is_empty() {
        message.to_string()
    } else {
        format!("Field path \"{path}\": {message}")
    }))
}

fn invalid<T>(message: impl Into<String>) -> Result<T, Failure> {
    Err(Failure::Invalid(Stop::Failure(message.into())))
}

fn join(path: &str, key: impl fmt::Display) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// Whether the root document can have keys that the expected document does
/// not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraRootKeys {
    Allowed,
    Refused,
}

/// Whether `$$` keys are operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operators {
    Used,
    Compared,
}

/// The constraint.
#[derive(Debug)]
pub struct Matches<'a> {
    value: Node,
    entities: Option<&'a EntityMap>,
    extra_root_keys: ExtraRootKeys,
    operators: Operators,
}

impl<'a> Matches<'a> {
    /// `new Matches($value, $entityMap)`.
    pub fn new(value: &Value, entities: Option<&'a EntityMap>) -> Self {
        Self::with_options(value, entities, ExtraRootKeys::Allowed, Operators::Used)
    }

    /// `new Matches($value, $entityMap, $allowExtraRootKeys,
    /// $allowOperators)`.
    pub fn with_options(
        value: &Value,
        entities: Option<&'a EntityMap>,
        extra_root_keys: ExtraRootKeys,
        operators: Operators,
    ) -> Self {
        Self {
            value: Node::new(value),
            entities,
            extra_root_keys,
            operators,
        }
    }

    /// `evaluate($other, '', true)`.
    pub fn evaluate(&self, actual: &Value) -> Checked<bool> {
        match self.matches(&self.value, &Node::new(actual), "") {
            Ok(()) => Ok(true),
            Err(Failure::Mismatch(_)) => Ok(false),
            Err(Failure::Invalid(stop)) => Err(stop),
        }
    }

    /// `assertThat($actual, $this, $message)`.
    pub fn check(&self, actual: &Value, message: &str) -> Checked {
        let actual = Node::new(actual);
        match self.matches(&self.value, &actual, "") {
            Ok(()) => Ok(()),
            Err(Failure::Mismatch(reason)) => fail(format!(
                "{message}\nFailed asserting that expected value matches actual value.\n{reason}\nexpected {}\n  actual {actual}",
                self.value
            )),
            Err(Failure::Invalid(stop)) => Err(stop),
        }
    }

    fn matches(&self, expected: &Node, actual: &Node, path: &str) -> Matched {
        match expected {
            Node::Array(expected) => self.matches_array(expected, actual, path),
            Node::Document(fields) => match expected.operator() {
                Some((name, operand)) if self.operators == Operators::Used => {
                    self.matches_operator(name, operand, actual, path)
                }
                _ => self.matches_document(fields, actual, path),
            },
            Node::Scalar(_) => equals(expected, actual, path),
        }
    }

    fn matches_array(&self, expected: &[Node], actual: &Node, path: &str) -> Matched {
        let Node::Array(actual) = actual else {
            return not_instance(path, actual, ARRAY);
        };
        if expected.len() != actual.len() {
            return mismatch(
                path,
                format!(
                    "$actual count is {}, expected {}",
                    actual.len(),
                    expected.len()
                ),
            );
        }
        let path = without_zero(path);
        expected
            .iter()
            .zip(actual)
            .enumerate()
            .try_for_each(|(key, (expected, actual))| {
                self.matches(expected, actual, &join(path, key))
            })
    }

    fn matches_document(&self, expected: &[(String, Node)], actual: &Node, path: &str) -> Matched {
        let Node::Document(actual) = actual else {
            return not_instance(path, actual, DOCUMENT);
        };
        let path = without_zero(path);
        for (key, expected) in expected {
            let found = actual.iter().find(|(name, _)| name == key);
            let operator = expected
                .operator()
                .filter(|_| self.operators == Operators::Used);
            let expected = match (operator, found) {
                (Some(("$$exists", operand)), _) => {
                    match (operand, found.is_some()) {
                        (Node::Scalar(Value::Bool(true)), false) => return missing(path, key),
                        (Node::Scalar(Value::Bool(false)), true) => return unexpected(path, key),
                        (Node::Scalar(Value::Bool(_)), _) => {}
                        _ => return invalid("$$exists requires bool"),
                    }
                    continue;
                }
                (Some(("$$unsetOrMatches", _)), None) => continue,
                (Some(("$$unsetOrMatches", operand)), Some(_)) => operand,
                _ => expected,
            };
            let Some((_, actual)) = found else {
                return missing(path, key);
            };
            self.matches(expected, actual, &join(path, key))?;
        }
        if self.extra_root_keys == ExtraRootKeys::Allowed && path.is_empty() {
            return Ok(());
        }
        let extra = actual
            .iter()
            .find(|(key, _)| !expected.iter().any(|(name, _)| name == key));
        match extra {
            Some((key, _)) => unexpected(path, key),
            None => Ok(()),
        }
    }

    fn matches_operator(&self, name: &str, operand: &Node, actual: &Node, path: &str) -> Matched {
        match name {
            "$$exists" => match operand {
                Node::Scalar(Value::Bool(true)) => Ok(()),
                Node::Scalar(Value::Bool(false)) => {
                    unexpected(path, path.rsplit('.').next().unwrap_or_default())
                }
                _ => invalid("$$exists requires bool"),
            },
            "$$type" => matches_type(operand, actual, path),
            "$$matchAsDocument" => self.matches_json(operand, actual, path),
            "$$matchAsRoot" => {
                let prefix = "$actual did not match as root-level document";
                self.matches_as_root(operand, actual, ExtraRootKeys::Allowed)
                    .or_else(|failure| nested_failure(failure, path, prefix))
            }
            "$$matchesEntity" => {
                let (entities, id) = self.entity(name, operand)?;
                let entity = entities.value(&id).map_err(Failure::Invalid)?;
                self.matches(&Node::new(&entity), actual, path)
            }
            "$$matchesHexBytes" => matches_hex_bytes(operand, actual, path),
            "$$unsetOrMatches" => {
                if path.is_empty() && matches!(actual, Node::Scalar(Value::Null)) {
                    return Ok(());
                }
                self.matches(operand, actual, path)
            }
            "$$sessionLsid" => {
                let (entities, id) = self.entity(name, operand)?;
                let lsid = entities.logical_session_id(&id).map_err(Failure::Invalid)?;
                equals(&Node::new(&lsid), actual, path)
            }
            "$$lte" => match (operand.number(), actual.number()) {
                (None, _) => invalid("$$lte requires number"),
                (_, None) => invalid("$actual operand for $$lte should be a number"),
                (Some(limit), Some(number)) if number.at_most(limit) => Ok(()),
                _ => invalid(format!("{actual} is not equal to {operand} or less")),
            },
            _ => invalid(format!("unsupported operator: {name}")),
        }
    }

    /// Compares `actual` with `operand` as a root document of its own.
    fn matches_as_root(
        &self,
        operand: &Node,
        actual: &Node,
        extra_root_keys: ExtraRootKeys,
    ) -> Matched {
        let constraint = Self {
            value: operand.clone(),
            entities: self.entities,
            extra_root_keys,
            operators: Operators::Used,
        };
        constraint.matches(operand, actual, "")
    }

    /// The entity map, and the entity's name that an operator gives.
    fn entity(&self, operator: &str, operand: &Node) -> Result<(&'a EntityMap, String), Failure> {
        let Some(entities) = self.entities else {
            return invalid(format!("{operator} requires EntityMap"));
        };
        operand.string().map_or_else(
            || invalid(format!("{operator} requires string")),
            |id| Ok((entities, id)),
        )
    }

    /// `$$matchAsDocument`: the value is a JSON text.
    fn matches_json(&self, operand: &Node, actual: &Node, path: &str) -> Matched {
        if !matches!(operand, Node::Document(_)) {
            return invalid("$$matchAsDocument requires a BSON document");
        }
        let Some(json) = actual.string() else {
            return invalid("$$matchAsDocument requires actual value to be a JSON string");
        };
        if !json.trim_start().starts_with('{') {
            return invalid(
                "$$matchAsDocument requires actual value to be a JSON string denoting an object",
            );
        }
        let document = Document::from_json(json.as_bytes())
            .and_then(|document| document.to_php(&TypeMap::default()))
            .map_err(|thrown| Failure::Invalid(thrown.into()))?;
        self.matches_as_root(operand, &Node::new(&document), ExtraRootKeys::Refused)
            .or_else(|failure| nested_failure(failure, path, &format!("{json} did not match")))
    }
}

/// The failure of a nested constraint.
fn nested_failure(failure: Failure, path: &str, prefix: &str) -> Matched {
    match failure {
        Failure::Mismatch(reason) => mismatch(path, format!("{prefix}: {reason}")),
        invalid @ Failure::Invalid(_) => Err(invalid),
    }
}

/// PHP's `empty('0')` is true: the path of the first element of a list is
/// no path.
fn without_zero(path: &str) -> &str {
    if path == "0" { "" } else { path }
}

fn not_instance(path: &str, actual: &Node, class: &str) -> Matched {
    let actual = actual.debug_type();
    mismatch(
        path,
        format!("{actual} is not instance of expected class \"{class}\""),
    )
}

fn missing(path: &str, key: &str) -> Matched {
    mismatch(
        path,
        format!("$actual does not have expected key \"{key}\""),
    )
}

fn unexpected(path: &str, key: &str) -> Matched {
    mismatch(path, format!("$actual has unexpected key \"{key}\""))
}

fn matches_type(operand: &Node, actual: &Node, path: &str) -> Matched {
    let names = match operand {
        Node::Array(names) => names.iter().map(Node::string).collect(),
        _ => operand.string().map(|name| vec![name]),
    };
    let Some(names) = names else {
        return invalid("$$type requires string or string[]");
    };
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let constraint = IsBsonType::any_of(&names).or_else(invalid)?;
    let is_match = match actual {
        Node::Array(_) => names.contains(&"array"),
        Node::Document(_) => names.contains(&"object"),
        Node::Scalar(value) => constraint.evaluate(value),
    };
    if is_match {
        return Ok(());
    }
    let names = names.join(", ");
    mismatch(
        path,
        format!("{actual} is not an expected BSON type: {names}"),
    )
}

fn matches_hex_bytes(operand: &Node, actual: &Node, path: &str) -> Matched {
    let Some(hex) = operand.string() else {
        return invalid("$$matchesHexBytes requires string");
    };
    let Some(bytes) = hex2bin(hex.as_bytes()) else {
        return invalid("$$matchesHexBytes requires pairs of hex chars");
    };
    match actual {
        Node::Scalar(Value::String(actual)) if actual.as_bytes() == bytes => Ok(()),
        Node::Scalar(Value::String(actual)) => {
            let actual = actual.to_string_lossy();
            mismatch(
                path,
                format!("{actual} does not match expected hex bytes: {hex}"),
            )
        }
        _ => invalid("$actual is not of type string"),
    }
}

/// `assertEquals($expected, $actual, $keyPath)`.
fn equals(expected: &Node, actual: &Node, path: &str) -> Matched {
    let numbers = (expected.number(), actual.number());
    let (expected_type, actual_type) = (expected.debug_type(), actual.debug_type());
    if expected_type != actual_type && matches!(numbers, (None, None)) {
        return mismatch(
            path,
            format!("{actual_type} is not expected type \"{expected_type}\""),
        );
    }
    if is_equal(expected, actual) {
        return Ok(());
    }
    let reason = if expected.string().is_some() && actual.string().is_some() {
        format!("Failed asserting that two strings are equal. {expected} {actual}")
    } else {
        format!("Failed asserting that {actual} matches expected {expected}.")
    };
    mismatch(path, reason)
}

fn is_equal(expected: &Node, actual: &Node) -> bool {
    if let (Some(expected), Some(actual)) = (expected.number(), actual.number()) {
        return expected.equals(actual);
    }
    match (expected, actual) {
        (Node::Scalar(Value::String(expected)), Node::Scalar(Value::String(actual))) => {
            expected == actual
        }
        // A string is never equal to a number.
        (Node::Scalar(Value::String(_)), _) | (_, Node::Scalar(Value::String(_))) => false,
        (Node::Scalar(expected), Node::Scalar(actual)) => loose_equals(expected, actual),
        (Node::Document(expected), Node::Document(actual)) => {
            expected.len() == actual.len()
                && expected.iter().all(|(key, value)| {
                    actual
                        .iter()
                        .any(|(name, actual)| name == key && is_equal(value, actual))
                })
        }
        (Node::Array(expected), Node::Array(actual)) => {
            expected.len() == actual.len()
                && expected
                    .iter()
                    .zip(actual)
                    .all(|(expected, actual)| is_equal(expected, actual))
        }
        _ => false,
    }
}
