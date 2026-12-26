//! The other BSON value classes: `Int64`, `Decimal128`, `Timestamp`,
//! `Regex`, `Javascript`, `MinKey`, `MaxKey` and the deprecated `Symbol`,
//! `Undefined` and `DBPointer`.
//!
//! Upstream: none

use std::cmp;
use std::str::{self, FromStr};

use mongodb::bson;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value};

use crate::exception;

/// The `jsonSerialize()` array `[$key => $value]`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the return type of `PhpObject::json_serialize`"
)]
fn json(key: &str, value: Value) -> Option<Result<Value, Thrown>> {
    Some(Ok(Value::Array(PhpArray::from_iter([(key, value)]))))
}

/// `MongoDB\BSON\Int64`: a 64-bit integer, which ext-mongodb 2 decodes
/// every BSON int64 into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Int64(i64);

impl Int64 {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Int64";

    /// `new Int64($value)`.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// The integer.
    pub const fn value(self) -> i64 {
        self.0
    }

    /// The integer as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Int64 {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("integer", Value::from(self.0.to_string()))])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(None, class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.0.to_string()))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        json("$numberLong", Value::from(self.0.to_string()))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "__tostring" => Some(Ok(Value::from(self.0.to_string()))),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }

    fn compare_to(&self, other: &dyn PhpObject) -> Option<cmp::Ordering> {
        other
            .downcast_ref::<Self>()
            .map(|other| self.0.cmp(&other.0))
    }
}

/// `MongoDB\BSON\Decimal128`: an IEEE 754 decimal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal128(bson::Decimal128);

impl Decimal128 {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Decimal128";

    /// `new Decimal128($value)`.
    pub fn new(value: &[u8]) -> Result<Self, Thrown> {
        str::from_utf8(value)
            .ok()
            .and_then(|text| bson::Decimal128::from_str(text).ok())
            .map(Self)
            .ok_or_else(|| {
                exception::invalid_argument(format!(
                    "Error parsing Decimal128 string: {}",
                    String::from_utf8_lossy(value)
                ))
            })
    }

    /// The decimal of the driver's type.
    pub(crate) const fn from_decimal(decimal: bson::Decimal128) -> Self {
        Self(decimal)
    }

    /// The driver's type.
    pub(crate) const fn decimal(&self) -> bson::Decimal128 {
        self.0
    }

    /// The value as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Decimal128 {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("dec", Value::from(self.0.to_string()))])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\Decimal128Interface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.0.to_string()))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        json("$numberDecimal", Value::from(self.0.to_string()))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "__tostring" => Some(Ok(Value::from(self.0.to_string()))),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }
}

/// `MongoDB\BSON\Timestamp`: an increment and seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Timestamp {
    increment: u32,
    timestamp: u32,
}

impl Timestamp {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Timestamp";

    /// `new Timestamp($increment, $timestamp)`: unsigned 32-bit integers.
    pub fn new(increment: i64, timestamp: i64) -> Result<Self, Thrown> {
        let increment = u32::try_from(increment).map_err(|_| {
            exception::invalid_argument(format!(
                "Expected increment to be an unsigned 32-bit integer, {increment} given"
            ))
        })?;
        let timestamp = u32::try_from(timestamp).map_err(|_| {
            exception::invalid_argument(format!(
                "Expected timestamp to be an unsigned 32-bit integer, {timestamp} given"
            ))
        })?;
        Ok(Self {
            increment,
            timestamp,
        })
    }

    /// The timestamp of the driver's type.
    pub(crate) const fn from_bson(timestamp: bson::Timestamp) -> Self {
        Self {
            increment: timestamp.increment,
            timestamp: timestamp.time,
        }
    }

    /// The driver's type.
    pub(crate) const fn to_bson(self) -> bson::Timestamp {
        bson::Timestamp {
            time: self.timestamp,
            increment: self.increment,
        }
    }

    /// `getIncrement()`.
    pub const fn increment(self) -> u32 {
        self.increment
    }

    /// `getTimestamp()`.
    pub const fn timestamp(self) -> u32 {
        self.timestamp
    }

    /// The value as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Timestamp {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("increment", Value::from(self.increment.to_string())),
            ("timestamp", Value::from(self.timestamp.to_string())),
        ])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\TimestampInterface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(format!(
            "[{}:{}]",
            self.increment, self.timestamp
        )))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        json(
            "$timestamp",
            Value::Array(PhpArray::from_iter([
                ("t", Value::Int(i64::from(self.timestamp))),
                ("i", Value::Int(i64::from(self.increment))),
            ])),
        )
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "getincrement" => Some(Ok(Value::Int(i64::from(self.increment)))),
            "gettimestamp" => Some(Ok(Value::Int(i64::from(self.timestamp)))),
            "__tostring" => self.to_php_string().map(|s| Ok(Value::String(s))),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }

    fn compare_to(&self, other: &dyn PhpObject) -> Option<cmp::Ordering> {
        other
            .downcast_ref::<Self>()
            .map(|other| (self.timestamp, self.increment).cmp(&(other.timestamp, other.increment)))
    }
}

/// `MongoDB\BSON\Regex`: a pattern and its flags (kept sorted, as the
/// extension sorts them).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Regex {
    pattern: String,
    flags: String,
}

impl Regex {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Regex";

    /// `new Regex($pattern, $flags)`.
    pub fn new(pattern: &[u8], flags: &[u8]) -> Result<Self, Thrown> {
        if pattern.contains(&0) {
            return Err(exception::invalid_argument(
                "Pattern cannot contain null bytes",
            ));
        }
        if flags.contains(&0) {
            return Err(exception::invalid_argument(
                "Flags cannot contain null bytes",
            ));
        }
        let mut sorted: Vec<char> = String::from_utf8_lossy(flags).chars().collect();
        sorted.sort_unstable();
        Ok(Self {
            pattern: String::from_utf8_lossy(pattern).into_owned(),
            flags: sorted.into_iter().collect(),
        })
    }

    /// `getPattern()`.
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// `getFlags()`.
    pub fn flags(&self) -> &str {
        &self.flags
    }

    /// The value as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Regex {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("pattern", Value::from(self.pattern.as_str())),
            ("flags", Value::from(self.flags.as_str())),
        ])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\RegexInterface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(format!("/{}/{}", self.pattern, self.flags)))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        Some(Ok(Value::Array(PhpArray::from_iter([
            ("$regex", Value::from(self.pattern.as_str())),
            ("$options", Value::from(self.flags.as_str())),
        ]))))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "getpattern" => Some(Ok(Value::from(self.pattern.as_str()))),
            "getflags" => Some(Ok(Value::from(self.flags.as_str()))),
            "__tostring" => self.to_php_string().map(|s| Ok(Value::String(s))),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }
}

/// `MongoDB\BSON\Javascript`: code with an optional scope document.
#[derive(Debug, Clone, PartialEq)]
pub struct Javascript {
    code: String,
    scope: Option<Value>,
}

impl Javascript {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Javascript";

    /// `new Javascript($code, $scope)`.
    pub fn new(code: &[u8], scope: Option<Value>) -> Result<Self, Thrown> {
        if code.contains(&0) {
            return Err(exception::invalid_argument(
                "Code cannot contain null bytes",
            ));
        }
        Ok(Self {
            code: String::from_utf8_lossy(code).into_owned(),
            scope: scope.filter(|scope| !scope.is_null()),
        })
    }

    /// `getCode()`.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// `getScope()`.
    pub const fn scope(&self) -> Option<&Value> {
        self.scope.as_ref()
    }

    /// The value as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Javascript {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("code", Value::from(self.code.as_str())),
            ("scope", self.scope.clone().unwrap_or_default()),
        ])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\JavascriptInterface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.code.as_str()))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "getcode" | "__tostring" => Some(Ok(Value::from(self.code.as_str()))),
            "getscope" => Some(Ok(self.scope.clone().unwrap_or_default())),
            _ => None,
        }
    }
}

macro_rules! key_class {
    ($name:ident, $class:literal, $interface:literal, $json:literal) => {
        #[doc = concat!("`", $class, "`.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub struct $name;

        impl $name {
            /// The class name.
            pub const CLASS: &'static str = $class;

            /// The value as a PHP value.
            pub fn object(self) -> Value {
                Value::new_object(self)
            }
        }

        impl PhpObject for $name {
            fn class(&self) -> &str {
                Self::CLASS
            }

            fn properties(&self) -> PhpArray {
                PhpArray::new()
            }

            fn instance_of(&self, class: &str) -> bool {
                super::instance_of(Some($interface), class)
            }

            fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
                json($json, Value::Int(1))
            }
        }
    };
}

key_class!(
    MinKey,
    "MongoDB\\BSON\\MinKey",
    "MongoDB\\BSON\\MinKeyInterface",
    "$minKey"
);
key_class!(
    MaxKey,
    "MongoDB\\BSON\\MaxKey",
    "MongoDB\\BSON\\MaxKeyInterface",
    "$maxKey"
);

/// `MongoDB\BSON\Symbol` (deprecated BSON type, decoded only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol(pub String);

impl PhpObject for Symbol {
    fn class(&self) -> &'static str {
        "MongoDB\\BSON\\Symbol"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("symbol", Value::from(self.0.as_str()))])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(None, class)
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.0.as_str()))
    }
}

/// `MongoDB\BSON\Undefined` (deprecated BSON type, decoded only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Undefined;

impl PhpObject for Undefined {
    fn class(&self) -> &'static str {
        "MongoDB\\BSON\\Undefined"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(None, class)
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(""))
    }
}

/// `MongoDB\BSON\DBPointer` (deprecated BSON type, decoded only): the
/// driver's value, written back unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbPointer(pub(crate) bson::DbPointer);

impl PhpObject for DbPointer {
    fn class(&self) -> &'static str {
        "MongoDB\\BSON\\DBPointer"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(None, class)
    }
}
