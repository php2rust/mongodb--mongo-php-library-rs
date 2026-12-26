//! The library's functions (`MongoDB\object()`, `MongoDB\with_transaction()`
//! and the internal helpers the operations use).
//!
//! Upstream: mongodb/mongodb src/functions.php

use php2rs_compatibility_tools::value::deep_clone::DeepCloner;
use php2rs_compatibility_tools::value::object::{StdClass, is_instance};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{Document, PackedArray, SERIALIZABLE, TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::{ReadPreference, Session, WValue, WriteConcern};

use crate::exception;

/// `MongoDB\object(...$values)`: a `stdClass` with the named arguments as
/// properties.
pub fn object(values: PhpArray) -> Value {
    StdClass::object(values)
}

/// `is_document()`: an array, or an object other than a `PackedArray`.
pub fn is_document(document: &Value) -> bool {
    match document {
        Value::Array(_) => true,
        Value::Object(object) => object.downcast_ref::<PackedArray>().is_none(),
        _ => false,
    }
}

/// `apply_type_map_to_document()`: the document encoded to BSON and
/// decoded with `type_map`.
pub fn apply_type_map_to_document(document: &Value, type_map: &PhpArray) -> Result<Value, Thrown> {
    if !is_document(document) {
        return Err(exception::expected_document_type("$document", document));
    }
    let type_map = TypeMap::from_php(type_map)?;
    Document::from_php(document)?.to_php(&type_map)
}

/// The type map `document_to_array()` decodes BSON with: nested documents
/// and arrays stay BSON.
const fn bson_type_map() -> TypeMap {
    TypeMap {
        root: Some(TypeMapEntry::Array),
        document: Some(TypeMapEntry::Bson),
        array: Some(TypeMapEntry::Bson),
        field_paths: Vec::new(),
    }
}

/// `document_to_array()`: a document's fields as an array (a BSON
/// document's top level, `bsonSerialize()`'s result, or an object's
/// public properties).
pub fn document_to_array(document: &Value) -> Result<PhpArray, Thrown> {
    let mut document = document.clone();
    if let Value::Object(object) = &document {
        if let Some(bson) = object.downcast_ref::<Document>() {
            return bson.to_php(&bson_type_map()).map(|value| match value {
                Value::Array(array) => array,
                _ => PhpArray::new(),
            });
        }
        if let Some(bson) = object.downcast_ref::<PackedArray>() {
            return bson.to_php(&bson_type_map()).map(|value| match value {
                Value::Array(array) => array,
                _ => PhpArray::new(),
            });
        }
        if is_instance(&**object, SERIALIZABLE)
            && let Some(serialized) = object.call_method("bsonSerialize", &[])
        {
            document = serialized?;
        }
    }
    Ok(match document {
        Value::Array(array) => array,
        Value::Object(object) => object.properties(),
        other => {
            return Err(Thrown::new(
                "TypeError",
                format!(
                    "MongoDB\\document_to_array(): Argument #1 ($document) must be of type object|array, {} given",
                    other.debug_type()
                ),
                0,
            ));
        }
    })
}

/// `is_first_key_operator()`: the document's first key starts with `$`.
pub fn is_first_key_operator(document: &Value) -> Result<bool, Thrown> {
    if let Value::Object(object) = document
        && object.downcast_ref::<PackedArray>().is_some()
    {
        return Ok(false);
    }
    let array = document_to_array(document)?;
    Ok(array
        .iter()
        .next()
        .and_then(|(key, _)| key.as_str().map(|key| key.as_bytes().starts_with(b"$")))
        .unwrap_or(false))
}

/// `is_pipeline()`: a non-empty list (or, with `allow_empty`, an empty
/// array) of documents whose first keys are operators.
pub fn is_pipeline(pipeline: &Value, allow_empty: bool) -> Result<bool, Thrown> {
    let mut pipeline = pipeline.clone();
    if let Value::Object(object) = &pipeline {
        if let Some(bson) = object.downcast_ref::<PackedArray>() {
            pipeline = bson.to_php(&bson_type_map())?;
        } else if is_instance(&**object, SERIALIZABLE)
            && let Some(serialized) = object.call_method("bsonSerialize", &[])
        {
            pipeline = serialized?;
        }
    }
    let Value::Array(pipeline) = pipeline else {
        return Ok(false);
    };
    if pipeline.is_empty() {
        return Ok(allow_empty);
    }
    if !pipeline.is_list() {
        return Ok(false);
    }
    for stage in pipeline.values() {
        if !is_document(stage) || !is_first_key_operator(stage)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `isset($options[$name])`: the option, if set and not `null`.
pub fn option<'a>(options: &'a PhpArray, name: &str) -> Option<&'a Value> {
    options
        .get(&Key::from(name))
        .filter(|value| !value.is_null())
}

/// The `session` option, if it is a session.
pub fn extract_session_from_options(options: &PhpArray) -> Option<&Session> {
    match option(options, "session") {
        Some(Value::Object(object)) => object.downcast_ref::<Session>(),
        _ => None,
    }
}

/// The `readPreference` option, if it is a read preference.
pub fn extract_read_preference_from_options(options: &PhpArray) -> Option<&ReadPreference> {
    match option(options, "readPreference") {
        Some(Value::Object(object)) => object.downcast_ref::<ReadPreference>(),
        _ => None,
    }
}

/// `is_in_transaction()`: the `session` option is in a transaction.
pub fn is_in_transaction(options: &PhpArray) -> bool {
    extract_session_from_options(options).is_some_and(Session::is_in_transaction)
}

/// `is_last_pipeline_operator_write()`: the last stage is `$merge` or
/// `$out`.
pub fn is_last_pipeline_operator_write(pipeline: &PhpArray) -> Result<bool, Thrown> {
    let Some(last) = pipeline.values().last() else {
        return Ok(false);
    };
    if !matches!(last, Value::Array(_) | Value::Object(_)) {
        return Ok(false);
    }
    let stage = document_to_array(last)?;
    Ok(stage
        .iter()
        .next()
        .and_then(|(key, _)| {
            key.as_str()
                .map(|key| key.as_bytes() == b"$merge" || key.as_bytes() == b"$out")
        })
        .unwrap_or(false))
}

/// `is_write_concern_acknowledged()`: `w` is not 0 (or -1), or `j` is
/// set.
pub fn is_write_concern_acknowledged(write_concern: &WriteConcern) -> bool {
    !matches!(write_concern.w(), Some(WValue::Nodes(0 | -1)))
        || write_concern.journal() == Some(true)
}

/// `create_namespace()`: `database.collection`, both names checked.
pub fn create_namespace(database_name: &str, collection_name: &str) -> Result<String, Thrown> {
    if database_name.is_empty() || database_name.contains(['.', '\0']) {
        return Err(exception::invalid_argument(format!(
            "$databaseName is invalid: {database_name}"
        )));
    }
    if collection_name.is_empty() || collection_name.contains('\0') {
        return Err(exception::invalid_argument(format!(
            "$collectionName is invalid: {collection_name}"
        )));
    }
    Ok(format!("{database_name}.{collection_name}"))
}

/// `recursive_copy()`: arrays copied element by element and objects
/// cloned (an object that cannot be cloned is kept).
pub fn recursive_copy(element: &Value) -> Value {
    match element {
        Value::Array(array) => Value::Array(
            array
                .iter()
                .map(|(key, value)| (key.clone(), recursive_copy(value)))
                .collect(),
        ),
        Value::Object(object) => DeepCloner::new()
            .object(object)
            .map_or_else(|_| element.clone(), Value::Object),
        other => other.clone(),
    }
}

/// `create_field_path_type_map()`: a type map for documents that are the
/// field `field_path` of the decoded documents.
pub fn create_field_path_type_map(type_map: &PhpArray, field_path: &str) -> PhpArray {
    let mut type_map = type_map.clone();
    let mut field_paths = PhpArray::new();
    if let Some(Value::Array(existing)) = type_map.get(&Key::from("fieldPaths")) {
        for (path, entry) in existing {
            let path = String::from_utf8_lossy(&path.bytes()).into_owned();
            field_paths.insert(
                Key::from(format!("{field_path}.{path}").as_str()),
                entry.clone(),
            );
        }
        type_map.insert(Key::from("fieldPaths"), Value::Array(field_paths.clone()));
    }
    if let Some(root) = option(&type_map, "root").cloned() {
        if let Some(Value::Array(paths)) = type_map.get(&Key::from("fieldPaths")) {
            field_paths = paths.clone();
        }
        field_paths.insert(Key::from(field_path), root);
        type_map.insert(Key::from("fieldPaths"), Value::Array(field_paths.clone()));
    }
    if let Some(array_path) = field_path.strip_suffix(".$") {
        if let Some(Value::Array(paths)) = type_map.get(&Key::from("fieldPaths")) {
            field_paths = paths.clone();
        }
        field_paths.insert(Key::from(array_path), Value::from("array"));
        type_map.insert(Key::from("fieldPaths"), Value::Array(field_paths));
    }
    type_map.insert(Key::from("root"), Value::from("object"));
    type_map
}
