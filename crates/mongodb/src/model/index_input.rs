//! `MongoDB\Model\IndexInput`: an index specification for
//! `createIndexes`, with a generated name.
//!
//! Upstream: mongodb/mongodb src/Model/IndexInput.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, PhpString, Thrown, Value, ops};
use php2rs_ext_mongodb::bson;

use crate::exception;
use crate::functions::{document_to_array, is_document};

/// `MongoDB\Model\IndexInput`: an index specification for `createIndexes`, with
/// a generated name.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexInput {
    index: PhpArray,
}

impl IndexInput {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\IndexInput";

    /// `new IndexInput($index)`: `key` is required, and `name` is
    /// generated from it when missing.
    pub fn new(mut index: PhpArray) -> Result<Self, Thrown> {
        let key = index
            .get(&Key::from("key"))
            .filter(|key| !key.is_null())
            .ok_or_else(|| {
                exception::invalid_argument(
                    "Required \"key\" document is missing from index specification",
                )
            })?;
        if !is_document(key) {
            return Err(exception::expected_document_type("\"key\" option", key));
        }
        for (field, order) in key_pairs(key)? {
            if !matches!(order, Value::Int(_) | Value::Float(_) | Value::String(_)) {
                let field = ops::to_string(&field)?.to_string_lossy().into_owned();
                return Err(exception::invalid_type(
                    &format!("order value for \"{field}\" field within \"key\" option"),
                    &order,
                    &["numeric or string"],
                ));
            }
        }

        if index.get(&Key::from("name")).is_none_or(Value::is_null) {
            let name =
                generate_index_name(&index.get(&Key::from("key")).cloned().unwrap_or_default())?;
            index.insert("name", Value::from(name));
        }
        let name = index.get(&Key::from("name")).cloned().unwrap_or_default();
        if !matches!(name, Value::String(_)) {
            return Err(exception::invalid_type(
                "\"name\" option",
                &name,
                &["string"],
            ));
        }
        Ok(Self { index })
    }

    /// `__toString()`: the index name.
    pub fn name(&self) -> String {
        match self.index.get(&Key::from("name")) {
            Some(Value::String(name)) => name.to_string_lossy().into_owned(),
            _ => String::new(),
        }
    }

    /// `bsonSerialize()`: the specification as a `stdClass`.
    pub fn bson_serialize(&self) -> Value {
        StdClass::object(self.index.clone())
    }

    /// The specification.
    pub const fn index(&self) -> &PhpArray {
        &self.index
    }

    /// The index input as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

/// `foreach ($index['key'] as $field => $order)`.
fn key_pairs(key: &Value) -> Result<Vec<(Value, Value)>, Thrown> {
    Ok(match key {
        Value::Array(array) => array
            .iter()
            .map(|(field, order)| (field.to_value(), order.clone()))
            .collect(),
        Value::Object(object) => match object.traverse() {
            Some(pairs) => pairs?,
            None => object
                .properties()
                .iter()
                .map(|(field, order)| (field.to_value(), order.clone()))
                .collect(),
        },
        _ => Vec::new(),
    })
}

/// `generateIndexName()`: `field_order` pairs joined with `_`.
fn generate_index_name(key: &Value) -> Result<String, Thrown> {
    let mut name = String::new();
    for (field, order) in document_to_array(key)?.iter() {
        if !name.is_empty() {
            name.push('_');
        }
        name.push_str(&String::from_utf8_lossy(&field.bytes()));
        name.push('_');
        name.push_str(&ops::to_string(order)?.to_string_lossy());
    }
    Ok(name)
}

impl PhpObject for IndexInput {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [bson::SERIALIZABLE, bson::TYPE, "Stringable"]
            .iter()
            .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.name()))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "bsonserialize" => Some(Ok(self.bson_serialize())),
            "__tostring" => Some(Ok(Value::from(self.name()))),
            _ => None,
        }
    }
}
