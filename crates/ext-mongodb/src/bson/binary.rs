//! `MongoDB\BSON\Binary`.
//!
//! Upstream: none

use std::cmp;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value, base64};

use super::vector::{self, VectorType};
use crate::exception;

/// `MongoDB\BSON\Binary`: bytes and a subtype.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Binary {
    data: PhpString,
    subtype: u8,
}

impl Binary {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Binary";
    /// `Binary::TYPE_GENERIC`.
    pub const TYPE_GENERIC: u8 = 0;
    /// `Binary::TYPE_FUNCTION`.
    pub const TYPE_FUNCTION: u8 = 1;
    /// `Binary::TYPE_OLD_BINARY`: deprecated.
    pub const TYPE_OLD_BINARY: u8 = 2;
    /// `Binary::TYPE_OLD_UUID`: deprecated.
    pub const TYPE_OLD_UUID: u8 = 3;
    /// `Binary::TYPE_UUID`.
    pub const TYPE_UUID: u8 = 4;
    /// `Binary::TYPE_MD5`.
    pub const TYPE_MD5: u8 = 5;
    /// `Binary::TYPE_ENCRYPTED`: a value of client-side encryption.
    pub const TYPE_ENCRYPTED: u8 = 6;
    /// `Binary::TYPE_COLUMN`: the compressed data of a time series collection.
    pub const TYPE_COLUMN: u8 = 7;
    /// `Binary::TYPE_SENSITIVE`: data that logs must not show.
    pub const TYPE_SENSITIVE: u8 = 8;
    /// `Binary::TYPE_VECTOR`.
    pub const TYPE_VECTOR: u8 = 9;
    /// `Binary::TYPE_USER_DEFINED`: the first type for the use of an
    /// application; 255 is the last one.
    pub const TYPE_USER_DEFINED: u8 = 128;

    /// `new Binary($data, $type)`: the type is a byte, and a UUID's data
    /// is 16 bytes long.
    pub fn new(data: impl Into<PhpString>, subtype: i64) -> Result<Self, Thrown> {
        let data = data.into();
        let subtype = u8::try_from(subtype).map_err(|_| {
            exception::invalid_argument(format!(
                "Expected type to be an unsigned 8-bit integer, {subtype} given"
            ))
        })?;
        if matches!(subtype, Self::TYPE_OLD_UUID | Self::TYPE_UUID) && data.len() != 16 {
            return Err(exception::invalid_argument(format!(
                "Expected UUID length to be 16 bytes, {} given",
                data.len()
            )));
        }
        if subtype == Self::TYPE_VECTOR && !vector::is_valid(data.as_bytes()) {
            return Err(exception::invalid_argument("Binary vector data is invalid"));
        }
        Ok(Self { data, subtype })
    }

    /// A binary value read from BSON, which the encoder already checked.
    pub(crate) fn from_parts(data: impl Into<PhpString>, subtype: u8) -> Self {
        Self {
            data: data.into(),
            subtype,
        }
    }

    /// `getData()`.
    pub const fn data(&self) -> &PhpString {
        &self.data
    }

    /// `getType()`.
    pub const fn subtype(&self) -> u8 {
        self.subtype
    }

    /// The value as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Binary {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("data", Value::String(self.data.clone())),
            ("type", Value::Int(i64::from(self.subtype))),
        ])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\BinaryInterface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(self.data.clone())
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        Some(Ok(Value::Array(PhpArray::from_iter([
            ("$binary", Value::from(base64::encode(self.data.as_bytes()))),
            ("$type", Value::from(format!("{:02x}", self.subtype))),
        ]))))
    }

    fn methods(&self) -> Vec<String> {
        [
            "getData",
            "getType",
            "getVectorType",
            "jsonSerialize",
            "toArray",
            "__toString",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "getdata" | "__tostring" => Some(Ok(Value::String(self.data.clone()))),
            "gettype" => Some(Ok(Value::Int(i64::from(self.subtype)))),
            "getvectortype" => Some(self.vector_type().map(VectorType::value)),
            "toarray" => Some(self.to_array().map(Value::Array)),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }

    fn compare_to(&self, other: &dyn PhpObject) -> Option<cmp::Ordering> {
        other.downcast_ref::<Self>().map(|other| {
            (self.data.len(), self.subtype, self.data.as_bytes()).cmp(&(
                other.data.len(),
                other.subtype,
                other.data.as_bytes(),
            ))
        })
    }
}
