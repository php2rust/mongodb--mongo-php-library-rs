//! PHP values into BSON, as the extension encodes them.
//!
//! Upstream: none
//!
//! A PHP array whose keys are 0, 1, 2, ... in order is a BSON array; any
//! other array, a `stdClass` and a plain object (its public properties) is
//! a document. An int is an int32 when it fits, else an int64. Objects of
//! the BSON classes are their BSON values; a `MongoDB\BSON\Serializable`
//! is what its `bsonSerialize()` returns; a backed enum is its value.

use std::mem;

use mongodb::bson::spec::BinarySubtype;
use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::object::{EnumCase, is_instance};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};

use super::{
    Binary, DbPointer, Decimal128, Document, Int64, Javascript, MaxKey, MinKey, ObjectId,
    PERSISTABLE, PackedArray, Regex, SERIALIZABLE, Symbol, Timestamp, Undefined, UtcDateTime,
};
use crate::exception;

/// `Document::fromPHP($value)`: a PHP array or object as a BSON document.
pub fn from_php(value: &Value) -> Result<bson::Document, Thrown> {
    match value {
        Value::Array(array) => encode_document(array, &mut Vec::new()),
        Value::Object(object) => root_object(object),
        other => Err(exception::unexpected_value(format!(
            "Expected document to be an array or object, {} given",
            other.debug_type()
        ))),
    }
}

/// One PHP value as a BSON value (a document's field).
pub fn from_php_value(value: &Value) -> Result<Bson, Thrown> {
    encode(value, &mut Vec::new())
}

fn root_object(object: &Object) -> Result<bson::Document, Thrown> {
    if let Some(document) = object.downcast_ref::<Document>() {
        return Ok(document.document().clone());
    }
    if object.downcast_ref::<EnumCase>().is_some() {
        return Err(exception::unexpected_value(format!(
            "Enum {} cannot be serialized as a root element",
            object.class()
        )));
    }
    if is_instance(&**object, SERIALIZABLE) {
        let data = serialize(object)?;
        let mut document = match &data {
            Value::Array(array) => encode_document(array, &mut Vec::new())?,
            Value::Object(inner) => encode_document(&public_properties(inner), &mut Vec::new())?,
            _ => unreachable_serialized(object, &data)?,
        };
        if is_instance(&**object, PERSISTABLE) {
            add_pclass(&mut document, object.class());
        }
        return Ok(document);
    }
    if is_instance(&**object, super::TYPE) {
        return Err(exception::unexpected_value(format!(
            "{} instance {} cannot be serialized as a root element",
            super::TYPE,
            object.class()
        )));
    }
    encode_document(&public_properties(object), &mut Vec::new())
}

/// `bsonSerialize()`, which must give an array or an object.
fn serialize(object: &Object) -> Result<Value, Thrown> {
    let data = object
        .call_method("bsonSerialize", &[])
        .unwrap_or_else(|| Ok(Value::Array(PhpArray::new())))?;
    match &data {
        Value::Array(_) | Value::Object(_) => Ok(data),
        _ => unreachable_serialized::<Value>(object, &data),
    }
}

fn unreachable_serialized<T>(object: &Object, data: &Value) -> Result<T, Thrown> {
    Err(exception::unexpected_value(format!(
        "Expected {}::bsonSerialize() to return an array, stdClass, {}, or {}, {} given",
        object.class(),
        Document::CLASS,
        PackedArray::CLASS,
        data.debug_type()
    )))
}

/// `__pclass`: the class name as user-defined binary data, first.
fn add_pclass(document: &mut bson::Document, class: &str) {
    document.remove("__pclass");
    let mut with_class = bson::Document::new();
    with_class.insert(
        "__pclass",
        Bson::Binary(bson::Binary {
            subtype: BinarySubtype::UserDefined(Binary::TYPE_USER_DEFINED),
            bytes: class.as_bytes().to_vec(),
        }),
    );
    with_class.extend(mem::take(document));
    *document = with_class;
}

/// The public properties `get_object_vars()` gives from outside.
fn public_properties(object: &Object) -> PhpArray {
    object.properties()
}

fn key_text(key: &Key, path: &[String]) -> Result<String, Thrown> {
    let bytes = key.bytes();
    if let Some(position) = bytes.iter().position(|&b| b == 0) {
        return Err(exception::unexpected_value(format!(
            "BSON keys cannot contain null bytes. Unexpected null byte after \"{}\".",
            String::from_utf8_lossy(&bytes[..position])
        )));
    }
    String::from_utf8(bytes.into_owned()).map_err(|error| {
        let mut path = path.to_vec();
        path.push(String::from_utf8_lossy(error.as_bytes()).into_owned());
        exception::unexpected_value(format!(
            "Detected invalid UTF-8 for field path \"{}\"",
            path.join(".")
        ))
    })
}

fn encode_document(array: &PhpArray, path: &mut Vec<String>) -> Result<bson::Document, Thrown> {
    let mut document = bson::Document::new();
    for (key, value) in array {
        let key = key_text(key, path)?;
        path.push(key.clone());
        let encoded = encode(value, path);
        path.pop();
        document.insert(key, encoded?);
    }
    Ok(document)
}

fn encode_array(array: &PhpArray, path: &mut Vec<String>) -> Result<Vec<Bson>, Thrown> {
    let mut list = Vec::with_capacity(array.len());
    for (key, value) in array {
        path.push(key_text(key, path)?);
        let encoded = encode(value, path);
        path.pop();
        list.push(encoded?);
    }
    Ok(list)
}

fn encode(value: &Value, path: &mut Vec<String>) -> Result<Bson, Thrown> {
    Ok(match value {
        Value::Null => Bson::Null,
        Value::Bool(b) => Bson::Boolean(*b),
        Value::Int(i) => i32::try_from(*i).map_or(Bson::Int64(*i), Bson::Int32),
        Value::Float(f) => Bson::Double(*f),
        Value::String(s) => match s.to_str() {
            Some(text) => Bson::String(text.to_owned()),
            None => {
                return Err(exception::unexpected_value(format!(
                    "Detected invalid UTF-8 for field path \"{}\": {}",
                    path.join("."),
                    s.to_string_lossy()
                )));
            }
        },
        Value::Array(array) => {
            if array.is_list() {
                Bson::Array(encode_array(array, path)?)
            } else {
                Bson::Document(encode_document(array, path)?)
            }
        }
        Value::Object(object) => encode_object(object, path)?,
        Value::Resource(_) => {
            return Err(exception::unexpected_value(format!(
                "Got unsupported type \"resource\" for field path \"{}\"",
                path.join(".")
            )));
        }
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "one arm per BSON class, as the extension's encoder has"
)]
fn encode_object(object: &Object, path: &mut Vec<String>) -> Result<Bson, Thrown> {
    let any: &dyn PhpObject = &**object;
    if let Some(id) = any.downcast_ref::<ObjectId>() {
        return Ok(Bson::ObjectId(id.oid()));
    }
    if let Some(date) = any.downcast_ref::<UtcDateTime>() {
        return Ok(Bson::DateTime(bson::DateTime::from_millis(date.millis())));
    }
    if let Some(binary) = any.downcast_ref::<Binary>() {
        return Ok(Bson::Binary(bson::Binary {
            subtype: BinarySubtype::from(binary.subtype()),
            bytes: binary.data().as_bytes().to_vec(),
        }));
    }
    if let Some(int) = any.downcast_ref::<Int64>() {
        return Ok(Bson::Int64(int.value()));
    }
    if let Some(decimal) = any.downcast_ref::<Decimal128>() {
        return Ok(Bson::Decimal128(decimal.decimal()));
    }
    if let Some(timestamp) = any.downcast_ref::<Timestamp>() {
        return Ok(Bson::Timestamp(timestamp.to_bson()));
    }
    if let Some(regex) = any.downcast_ref::<Regex>() {
        let pattern = regex.pattern().to_owned().try_into();
        let options = regex.flags().to_owned().try_into();
        return match (pattern, options) {
            (Ok(pattern), Ok(options)) => {
                Ok(Bson::RegularExpression(bson::Regex { pattern, options }))
            }
            _ => Err(exception::unexpected_value(
                "Pattern cannot contain null bytes",
            )),
        };
    }
    if let Some(code) = any.downcast_ref::<Javascript>() {
        return Ok(match code.scope() {
            None => Bson::JavaScriptCode(code.code().to_owned()),
            Some(scope) => Bson::JavaScriptCodeWithScope(bson::JavaScriptCodeWithScope {
                code: code.code().to_owned(),
                scope: from_php(scope)?,
            }),
        });
    }
    if any.downcast_ref::<MinKey>().is_some() {
        return Ok(Bson::MinKey);
    }
    if any.downcast_ref::<MaxKey>().is_some() {
        return Ok(Bson::MaxKey);
    }
    if let Some(symbol) = any.downcast_ref::<Symbol>() {
        return Ok(Bson::Symbol(symbol.0.clone()));
    }
    if any.downcast_ref::<Undefined>().is_some() {
        return Ok(Bson::Undefined);
    }
    if let Some(pointer) = any.downcast_ref::<DbPointer>() {
        return Ok(Bson::DbPointer(pointer.0.clone()));
    }
    if let Some(document) = any.downcast_ref::<Document>() {
        return Ok(Bson::Document(document.document().clone()));
    }
    if let Some(array) = any.downcast_ref::<PackedArray>() {
        return Ok(Bson::Array(array.array().clone()));
    }
    if let Some(case) = any.downcast_ref::<EnumCase>() {
        return match case.value() {
            Some(value) => encode(value, path),
            None => Err(exception::unexpected_value(format!(
                "Non-backed enum {} cannot be serialized for field path \"{}\"",
                object.class(),
                path.join(".")
            ))),
        };
    }
    if is_instance(any, SERIALIZABLE) {
        let data = serialize(object)?;
        let persistable = is_instance(any, PERSISTABLE);
        return match &data {
            Value::Array(array) if array.is_list() && !persistable => {
                Ok(Bson::Array(encode_array(array, path)?))
            }
            Value::Array(array) => {
                let mut document = encode_document(array, path)?;
                if persistable {
                    add_pclass(&mut document, object.class());
                }
                Ok(Bson::Document(document))
            }
            Value::Object(inner) => {
                let mut document = encode_document(&public_properties(inner), path)?;
                if persistable {
                    add_pclass(&mut document, object.class());
                }
                Ok(Bson::Document(document))
            }
            _ => unreachable_serialized(object, &data),
        };
    }
    if is_instance(any, super::TYPE) {
        return Err(exception::unexpected_value(format!(
            "Unexpected {} instance: {}",
            super::TYPE,
            object.class()
        )));
    }
    Ok(Bson::Document(encode_document(
        &public_properties(object),
        path,
    )?))
}
