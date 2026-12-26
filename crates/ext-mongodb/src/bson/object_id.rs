//! `MongoDB\BSON\ObjectId`.
//!
//! Upstream: none

use std::{cmp, str};

use mongodb::bson::oid;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value};

use crate::exception;

/// `MongoDB\BSON\ObjectId`: twelve bytes, written as 24 hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(oid::ObjectId);

impl ObjectId {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\ObjectId";

    /// `new ObjectId()`: a fresh identifier.
    pub fn generate() -> Self {
        Self(oid::ObjectId::new())
    }

    /// `new ObjectId($id)`: 24 hexadecimal digits, in either case.
    pub fn parse(id: &[u8]) -> Result<Self, Thrown> {
        str::from_utf8(id)
            .ok()
            .filter(|text| text.len() == 24)
            .and_then(|text| oid::ObjectId::parse_str(text).ok())
            .map(Self)
            .ok_or_else(|| {
                exception::invalid_argument(format!(
                    "Error parsing ObjectId string: {}",
                    String::from_utf8_lossy(id)
                ))
            })
    }

    /// The identifier of the driver's type.
    pub(crate) const fn from_oid(oid: oid::ObjectId) -> Self {
        Self(oid)
    }

    /// The driver's type.
    pub(crate) const fn oid(&self) -> oid::ObjectId {
        self.0
    }

    /// `getTimestamp()`: the seconds in the first four bytes.
    pub fn timestamp(&self) -> i64 {
        let bytes = self.0.bytes();
        i64::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// `(string) $id`: 24 lowercase hexadecimal digits.
    pub fn to_hex(self) -> String {
        self.0.to_hex()
    }

    /// The identifier as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for ObjectId {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("oid", Value::from(self.to_hex()))])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\ObjectIdInterface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.to_hex()))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        Some(Ok(Value::Array(PhpArray::from_iter([(
            "$oid",
            Value::from(self.to_hex()),
        )]))))
    }

    fn methods(&self) -> Vec<String> {
        ["getTimestamp", "jsonSerialize", "__toString"]
            .map(str::to_owned)
            .to_vec()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "gettimestamp" => Some(Ok(Value::Int(self.timestamp()))),
            "__tostring" => Some(Ok(Value::from(self.to_hex()))),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }

    fn compare_to(&self, other: &dyn PhpObject) -> Option<cmp::Ordering> {
        other
            .downcast_ref::<Self>()
            .map(|other| self.0.bytes().cmp(&other.0.bytes()))
    }
}
