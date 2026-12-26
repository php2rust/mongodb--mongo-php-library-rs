//! BSON into PHP values, through a type map.
//!
//! Upstream: none

use mongodb::bson::spec::BinarySubtype;
use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::object::{StdClass, is_instance};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};

use super::type_map::{TypeMap, TypeMapEntry};
use super::{
    Binary, DbPointer, Decimal128, Document, Int64, Javascript, MaxKey, MinKey, ObjectId,
    PERSISTABLE, PackedArray, Regex, Symbol, Timestamp, Undefined, UtcDateTime, registered_class,
};

/// Where the decoder is, and how it gives 64-bit integers.
#[derive(Default)]
struct State {
    path: Vec<String>,
    /// `MongoDB\BSON\Int64` objects instead of PHP integers.
    int64_objects: bool,
}

impl State {
    fn with_int64_objects() -> Self {
        Self {
            int64_objects: true,
            ..Self::default()
        }
    }
}

/// A document of the server as a PHP value: 64-bit integers are PHP
/// integers.
pub fn to_php(document: &bson::Document, type_map: &TypeMap) -> Result<Value, Thrown> {
    decode_document(
        document,
        type_map.root.as_ref(),
        type_map,
        &mut State::default(),
    )
}

/// One BSON value as [`to_php`] gives it, with embedded documents and
/// arrays decoded through `type_map`.
pub fn to_php_value(value: &Bson, type_map: &TypeMap) -> Result<Value, Thrown> {
    decode(value, type_map, &mut State::default())
}

/// `Document::toPHP($typeMap)`: 64-bit integers are `MongoDB\BSON\Int64`
/// objects.
pub fn document_to_php(document: &bson::Document, type_map: &TypeMap) -> Result<Value, Thrown> {
    decode_document(
        document,
        type_map.root.as_ref(),
        type_map,
        &mut State::with_int64_objects(),
    )
}

/// One field of a `Document` or `PackedArray`, as [`document_to_php`]
/// gives it.
pub fn field_to_php(value: &Bson, type_map: &TypeMap) -> Result<Value, Thrown> {
    decode(value, type_map, &mut State::with_int64_objects())
}

/// The key of a document field as a PHP array key ("1" becomes 1, as
/// PHP's arrays convert numeric strings).
fn key(name: &str) -> Key {
    Key::from(name)
}

fn decode_document(
    document: &bson::Document,
    entry: Option<&TypeMapEntry>,
    type_map: &TypeMap,
    state: &mut State,
) -> Result<Value, Thrown> {
    if matches!(entry, Some(TypeMapEntry::Bson)) {
        return Ok(Document::from_document(document.clone()).object());
    }
    let mut fields = PhpArray::new();
    for (name, value) in document {
        state.path.push(name.clone());
        let decoded = decode(value, type_map, state);
        state.path.pop();
        fields.insert(key(name), decoded?);
    }
    match entry {
        Some(TypeMapEntry::Array) => Ok(Value::Array(fields)),
        Some(TypeMapEntry::Object) => Ok(StdClass::object(fields)),
        // The class in the document goes before the one of the type map.
        Some(TypeMapEntry::Class(_, factory)) => {
            unserialize(persistable(document).unwrap_or_else(|| factory()), fields)
        }
        Some(TypeMapEntry::Bson) => Ok(Value::Null),
        None => match persistable(document) {
            Some(object) => unserialize(object, fields),
            None => Ok(StdClass::object(fields)),
        },
    }
}

/// The instance of the registered `Persistable` class that `__pclass`
/// names, if any.
fn persistable(document: &bson::Document) -> Option<Object> {
    let Some(Bson::Binary(binary)) = document.get("__pclass") else {
        return None;
    };
    if binary.subtype != BinarySubtype::UserDefined(Binary::TYPE_USER_DEFINED) {
        return None;
    }
    let (_, factory) = registered_class(&String::from_utf8_lossy(&binary.bytes))?;
    let object = factory();
    is_instance(&*object, PERSISTABLE).then_some(object)
}

/// `bsonUnserialize($data)` on a fresh instance.
fn unserialize(object: Object, data: PhpArray) -> Result<Value, Thrown> {
    if let Some(result) = object.call_method("bsonUnserialize", &[Value::Array(data)]) {
        result?;
    }
    Ok(Value::Object(object))
}

fn decode_array(items: &[Bson], type_map: &TypeMap, state: &mut State) -> Result<Value, Thrown> {
    let entry = type_map.field_path(&state.path).or(type_map.array.as_ref());
    if matches!(entry, Some(TypeMapEntry::Bson)) {
        return Ok(PackedArray::from_array(items.to_vec()).object());
    }
    let mut values = PhpArray::new();
    for (index, item) in items.iter().enumerate() {
        state.path.push(index.to_string());
        let decoded = decode(item, type_map, state);
        state.path.pop();
        values.insert(i64::try_from(index).unwrap_or(i64::MAX), decoded?);
    }
    match entry {
        Some(TypeMapEntry::Object) => Ok(StdClass::object(values)),
        Some(TypeMapEntry::Class(_, factory)) => unserialize(factory(), values),
        _ => Ok(Value::Array(values)),
    }
}

fn decode(value: &Bson, type_map: &TypeMap, state: &mut State) -> Result<Value, Thrown> {
    Ok(match value {
        Bson::Double(f) => Value::Float(*f),
        Bson::String(s) => Value::from(s.as_str()),
        Bson::Document(document) => {
            let entry = type_map
                .field_path(&state.path)
                .or(type_map.document.as_ref());
            decode_document(document, entry, type_map, state)?
        }
        Bson::Array(items) => decode_array(items, type_map, state)?,
        Bson::Binary(binary) => {
            Binary::from_parts(binary.bytes.clone(), u8::from(binary.subtype)).object()
        }
        Bson::Undefined => Value::new_object(Undefined),
        Bson::ObjectId(id) => ObjectId::from_oid(*id).object(),
        Bson::Boolean(b) => Value::Bool(*b),
        Bson::DateTime(date) => UtcDateTime::from_millis(date.timestamp_millis()).object(),
        Bson::Null => Value::Null,
        Bson::RegularExpression(regex) => Regex::new(
            regex.pattern.as_str().as_bytes(),
            regex.options.as_str().as_bytes(),
        )?
        .object(),
        Bson::DbPointer(pointer) => Value::new_object(DbPointer(pointer.clone())),
        Bson::JavaScriptCode(code) => Javascript::new(code.as_bytes(), None)?.object(),
        Bson::JavaScriptCodeWithScope(code) => {
            let scope = to_php(&code.scope, &TypeMap::default())?;
            Javascript::new(code.code.as_bytes(), Some(scope))?.object()
        }
        Bson::Symbol(symbol) => Value::new_object(Symbol(symbol.clone())),
        Bson::Int32(i) => Value::Int(i64::from(*i)),
        Bson::Timestamp(timestamp) => Timestamp::from_bson(*timestamp).object(),
        Bson::Int64(i) if state.int64_objects => Int64::new(*i).object(),
        Bson::Int64(i) => Value::Int(*i),
        Bson::Decimal128(decimal) => Decimal128::from_decimal(*decimal).object(),
        Bson::MaxKey => MaxKey.object(),
        Bson::MinKey => MinKey.object(),
    })
}
