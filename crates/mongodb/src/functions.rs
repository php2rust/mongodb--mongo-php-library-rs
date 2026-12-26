//! The library's functions (`MongoDB\object()`, `MongoDB\with_transaction()`
//! and the internal helpers the operations use).
//!
//! Upstream: mongodb/mongodb src/functions.php

use php2rs_compatibility_tools::value::deep_clone::DeepCloner;
use php2rs_compatibility_tools::value::object::{StdClass, is_instance};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{Document, PackedArray, SERIALIZABLE, TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::{Manager, ReadPreference, Server, Session, WValue, WriteConcern};
use psr_log::SharedLogger;

use crate::builder::{BuilderEncoder, Pipeline, instance_of};
use crate::codec::{Encoder, EncoderObject};
use crate::operation::{ListCollections, WithTransaction};
use crate::{PsrLogAdapter, exception};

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

/// The interface of the builder's stages.
const STAGE_INTERFACE: &str = "MongoDB\\Builder\\Type\\StageInterface";

/// `is_builder_pipeline()`: a list with a stage of the builder.
pub fn is_builder_pipeline(pipeline: &PhpArray) -> bool {
    pipeline.is_list()
        && pipeline
            .values()
            .any(|stage| instance_of(stage, STAGE_INTERFACE))
}

/// `$encoder->encodeIfSupported($value)`: with the default
/// `BuilderEncoder` when no encoder is given.
pub fn builder_encode(encoder: Option<&Value>, value: &Value) -> Result<Value, Thrown> {
    match encoder {
        Some(Value::Object(object)) if object.downcast_ref::<EncoderObject>().is_some() => {
            object.downcast_ref::<EncoderObject>().map_or_else(
                || Ok(value.clone()),
                |encoder| encoder.encoder().encode_if_supported(value),
            )
        }
        _ => BuilderEncoder::new().encode_if_supported(value),
    }
}

/// The pipeline argument of `aggregate()` and `watch()`: an array of
/// stages, also of the builder, or a `Pipeline`.
pub trait PipelineArgument {
    /// The argument as a PHP value.
    fn to_value(&self) -> Value;
}

impl PipelineArgument for &PhpArray {
    fn to_value(&self) -> Value {
        Value::Array((*self).clone())
    }
}

impl PipelineArgument for &Value {
    fn to_value(&self) -> Value {
        (*self).clone()
    }
}

/// The stages of a pipeline argument, encoded.
pub(crate) fn encode_pipeline(
    encoder: Option<&Value>,
    pipeline: &impl PipelineArgument,
) -> Result<PhpArray, Thrown> {
    let mut pipeline = pipeline.to_value();
    if let Value::Array(stages) = &pipeline
        && is_builder_pipeline(stages)
    {
        pipeline = Pipeline::new(stages)?;
    }
    match builder_encode(encoder, &pipeline)? {
        Value::Array(stages) => Ok(stages),
        other => Err(Thrown::new(
            "TypeError",
            format!(
                "MongoDB\\is_last_pipeline_operator_write(): Argument #1 ($pipeline) must be of type array, {} given",
                other.debug_type()
            ),
            0,
        )),
    }
}

/// `add_logger($logger)`: a PSR-3 logger for the messages of the driver and
/// of this library.
pub fn add_logger(logger: SharedLogger) {
    PsrLogAdapter::add_logger(logger);
}

/// `remove_logger($logger)`.
pub fn remove_logger(logger: &SharedLogger) {
    PsrLogAdapter::remove_logger(logger);
}

/// `with_transaction($session, $callback, $transactionOptions)`.
pub fn with_transaction(
    session: &Session,
    callback: impl FnMut(&Session) -> Result<(), Thrown>,
    transaction_options: &PhpArray,
) -> Result<(), Thrown> {
    WithTransaction::new(callback, transaction_options).execute(session)
}

/// `server_supports_feature()`: the server has the wire version.
pub fn server_supports_feature(server: &Server, feature: i64) -> Result<bool, Thrown> {
    let (min, max) = server.wire_versions()?;
    Ok(min <= feature && max >= feature)
}

/// `all_servers_support_write_stage_on_secondary()`: each server has
/// MongoDB 5.0 or newer.
pub fn all_servers_support_write_stage_on_secondary(servers: &[Server]) -> Result<bool, Thrown> {
    const WIRE_VERSION: i64 = 13;
    for server in servers {
        // A load balancer has MongoDB 5.0 or newer behind it.
        if server.server_type() != Server::TYPE_LOAD_BALANCER
            && !server_supports_feature(server, WIRE_VERSION)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `select_server()`: the server for the read preference of the options
/// or of the session's transaction.
pub fn select_server(manager: &Manager, options: &PhpArray) -> Result<Server, Thrown> {
    if let Some(preference) = extract_read_preference_from_options(options) {
        return manager.select_server(Some(preference));
    }
    let transaction_options = extract_session_from_options(options)
        .filter(|session| session.is_in_transaction())
        .and_then(Session::transaction_options)
        .unwrap_or_default();
    manager.select_server(extract_read_preference_from_options(&transaction_options))
}

/// `select_server_for_aggregate_write_stage()`: a secondary only when
/// each server can write from one. Sets the `readPreference` option.
pub fn select_server_for_aggregate_write_stage(
    manager: &Manager,
    options: &mut PhpArray,
) -> Result<Server, Thrown> {
    if extract_read_preference_from_options(options)
        .is_none_or(|preference| preference.mode() == ReadPreference::PRIMARY)
    {
        return select_server(manager, options);
    }
    let selected = select_server(manager, options);
    if !all_servers_support_write_stage_on_secondary(&manager.servers()?)? {
        options.insert(
            "readPreference",
            ReadPreference::new(ReadPreference::PRIMARY)?.object(),
        );
        if selected.as_ref().map_or(true, Server::is_secondary) {
            return select_server(manager, options);
        }
    }
    selected
}

/// `select_server_for_write()`: the primary, unless the options have a
/// read preference.
pub fn select_server_for_write(manager: &Manager, options: &PhpArray) -> Result<Server, Thrown> {
    let mut options = options.clone();
    if options.get(&Key::from("readPreference")).is_none() {
        options.insert(
            "readPreference",
            ReadPreference::new(ReadPreference::PRIMARY)?.object(),
        );
    }
    select_server(manager, &options)
}

/// `get_encrypted_fields_from_server()`: the `encryptedFields` option of
/// the collection.
pub fn get_encrypted_fields_from_server(
    database_name: &str,
    collection_name: &str,
    manager: &Manager,
) -> Result<Option<Value>, Thrown> {
    let filter = PhpArray::from_iter([("name", Value::from(collection_name))]);
    let options = PhpArray::from_iter([("filter", Value::Array(filter))]);
    let collections = ListCollections::new(database_name, &options)?.execute(manager)?;
    Ok(collections
        .first()
        .and_then(|info| option(&info.options(), "encryptedFields").cloned()))
}
