//! `MongoDB\BSON\Document` and `MongoDB\BSON\PackedArray`: BSON kept as
//! BSON.
//!
//! Upstream: none

use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpObject, PhpString, Thrown, Value, base64,
};

use super::type_map::{TypeMap, TypeMapEntry};
use super::{decode, encode, json, json_reader};
use crate::exception;

/// The type map `get()` and iteration use: nested documents and arrays
/// stay BSON.
const fn bson_type_map() -> TypeMap {
    TypeMap {
        root: Some(TypeMapEntry::Array),
        document: Some(TypeMapEntry::Bson),
        array: Some(TypeMapEntry::Bson),
        field_paths: Vec::new(),
    }
}

/// The bytes of a document, for the `data` property.
fn bytes(document: &bson::Document) -> Vec<u8> {
    document.to_vec().unwrap_or_default()
}

/// The length that BSON data states.
fn length(data: &[u8]) -> Option<usize> {
    usize::try_from(u32::from_le_bytes(*data.first_chunk()?)).ok()
}

/// `MongoDB\BSON\Document`: a BSON document that stays BSON until its fields
/// are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document(bson::Document);

impl Document {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\Document";

    /// `Document::fromPHP($value)`: encodes an array or an object.
    pub fn from_php(value: &Value) -> Result<Self, Thrown> {
        encode::from_php(value).map(Self)
    }

    /// `Document::fromBSON($bson)`: exactly one document.
    pub fn from_bson(data: &[u8]) -> Result<Self, Thrown> {
        let document = length(data)
            .and_then(|length| data.get(..length))
            .and_then(|data| bson::Document::from_reader(data).ok())
            .ok_or_else(|| {
                exception::unexpected_value("Could not read document from BSON reader")
            })?;
        if length(data) != Some(data.len()) {
            return Err(exception::unexpected_value(
                "Reading document did not exhaust input buffer",
            ));
        }
        Ok(Self(document))
    }

    /// `Document::fromJSON($json)`: extended JSON. Where the text has a key
    /// twice, the last value stays.
    pub fn from_json(json: &[u8]) -> Result<Self, Thrown> {
        json_reader::document(json).map(Self)
    }

    /// `(string) $document`: the BSON data.
    pub fn to_bson(&self) -> Result<Vec<u8>, Thrown> {
        self.0
            .to_vec()
            .map_err(|error| exception::unexpected_value(error.to_string()))
    }

    /// A document of the driver's type.
    pub(crate) const fn from_document(document: bson::Document) -> Self {
        Self(document)
    }

    /// The driver's type.
    pub(crate) const fn document(&self) -> &bson::Document {
        &self.0
    }

    /// `toPHP($typeMap)`.
    pub fn to_php(&self, type_map: &TypeMap) -> Result<Value, Thrown> {
        decode::document_to_php(&self.0, type_map)
    }

    /// `has($key)`.
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// `get($key)`: nested documents and arrays stay BSON.
    pub fn get(&self, key: &str) -> Result<Value, Thrown> {
        let value = self.0.get(key).ok_or_else(|| {
            exception::runtime(format!("Could not find key \"{key}\" in BSON document"))
        })?;
        decode::field_to_php(value, &bson_type_map())
    }

    /// `toCanonicalExtendedJSON()`: keeps the type of each value, for example
    /// `{"$numberInt": "1"}`.
    pub fn to_canonical_extended_json(&self) -> String {
        json::to_canonical_extended_json(&self.0)
    }

    /// `toRelaxedExtendedJSON()`: easier to read, but it does not keep the type
    /// of each number.
    pub fn to_relaxed_extended_json(&self) -> String {
        json::to_relaxed_extended_json(&self.0)
    }

    /// The document as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for Document {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("data", Value::from(base64::encode(&bytes(&self.0))))])
    }

    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        super::instance_of(None, class)
            || [
                "IteratorAggregate",
                "Traversable",
                "ArrayAccess",
                "Stringable",
            ]
            .iter()
            .any(|interface| class.eq_ignore_ascii_case(interface))
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.to_canonical_extended_json()))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let first = arguments.first();
        let text = |value: Option<&Value>| match value {
            Some(Value::String(s)) => s.to_string_lossy().into_owned(),
            Some(Value::Int(i)) => i.to_string(),
            _ => String::new(),
        };
        Some(match name.to_ascii_lowercase().as_str() {
            "tophp" => TypeMap::from_value(first).and_then(|type_map| self.to_php(&type_map)),
            "has" => Ok(Value::Bool(self.has(&text(first)))),
            "get" => self.get(&text(first)),
            "tocanonicalextendedjson" | "__tostring" => {
                Ok(Value::from(self.to_canonical_extended_json()))
            }
            "torelaxedextendedjson" => Ok(Value::from(self.to_relaxed_extended_json())),
            _ => return None,
        })
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        let key = Key::from_value(offset).map(|key| key.bytes().into_owned())?;
        Some(self.get(&String::from_utf8_lossy(&key)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        let key = Key::from_value(offset).map(|key| key.bytes().into_owned())?;
        Some(Ok(self.has(&String::from_utf8_lossy(&key))))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(
            self.0
                .iter()
                .map(|(key, value)| {
                    decode::field_to_php(value, &bson_type_map())
                        .map(|value| (Value::from(key.as_str()), value))
                })
                .collect(),
        )
    }
}

/// `MongoDB\BSON\PackedArray`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedArray(Vec<Bson>);

impl PackedArray {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\PackedArray";

    /// `PackedArray::fromPHP($array)`: a list.
    pub fn from_php(value: &PhpArray) -> Result<Self, Thrown> {
        if !value.is_list() {
            return Err(exception::invalid_argument(
                "Expected value to be a list, but given array is not",
            ));
        }
        value
            .values()
            .map(encode::from_php_value)
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }

    /// `PackedArray::fromJSON($json)`.
    pub fn from_json(json: &[u8]) -> Result<Self, Thrown> {
        json_reader::array(json).map(Self)
    }

    /// An array of the driver's type.
    pub(crate) const fn from_array(array: Vec<Bson>) -> Self {
        Self(array)
    }

    /// The driver's type.
    pub(crate) const fn array(&self) -> &Vec<Bson> {
        &self.0
    }

    /// `toPHP($typeMap)`.
    pub fn to_php(&self, type_map: &TypeMap) -> Result<Value, Thrown> {
        let mut map = type_map.clone();
        map.array = type_map.root.clone().or(map.array);
        decode::field_to_php(&Bson::Array(self.0.clone()), &map)
    }

    /// The array as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for PackedArray {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let mut document = bson::Document::new();
        for (index, value) in self.0.iter().enumerate() {
            document.insert(index.to_string(), value.clone());
        }
        PhpArray::from_iter([("data", Value::from(base64::encode(&bytes(&document))))])
    }

    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        super::instance_of(None, class)
            || [
                "IteratorAggregate",
                "Traversable",
                "ArrayAccess",
                "Stringable",
            ]
            .iter()
            .any(|interface| class.eq_ignore_ascii_case(interface))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "tophp" => Some(
                TypeMap::from_value(arguments.first()).and_then(|type_map| self.to_php(&type_map)),
            ),
            _ => None,
        }
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(
            self.0
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    decode::field_to_php(value, &bson_type_map())
                        .map(|value| (Value::Int(i64::try_from(index).unwrap_or(i64::MAX)), value))
                })
                .collect(),
        )
    }
}
