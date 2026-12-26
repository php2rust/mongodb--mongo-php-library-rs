//! `MongoDB\Tests\UnifiedSpecTests\ExpectedError` and `ExpectedResult`.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/ExpectedError.php tests/UnifiedSpecTests/ExpectedResult.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson::{Document, TypeMap};
use php2rs_ext_mongodb::driver::{BulkWriteCommandResult, WriteResult, has_error_label};
use php2rs_ext_mongodb::exception;
use php2rs_mongodb_mongodb::{
    BulkWriteResult, DeleteResult, InsertManyResult, InsertOneResult, UpdateResult,
};

use crate::entity_map::EntityMap;
use crate::matches::Matches;
use crate::util::{
    Checked, Stop, boolean, check, fail, field, integer, list, object, optional, string,
    string_key, strings,
};

/// The codes of the names that `BulkWriteException` and
/// `ExecutionTimeoutException` do not give.
const CODES: [(&str, i64); 5] = [
    ("Interrupted", 11601),
    ("MaxTimeMSExpired", 50),
    ("NoSuchTransaction", 251),
    ("OperationNotSupportedInTransaction", 263),
    ("WriteConflict", 112),
];

/// The property `name` of an exception.
fn property<'a, T: PhpObject>(thrown: &'a Thrown, name: &str) -> Option<&'a T> {
    match thrown.property(name) {
        Some(Value::Object(object)) => object.downcast_ref::<T>(),
        _ => None,
    }
}

fn is(thrown: &Thrown, class: &str) -> bool {
    exception::is_a(&thrown.class, class)
}

fn check_class(thrown: &Thrown, class: &str) -> Checked {
    check(is(thrown, class), || {
        format!("{} is not a {class}: {thrown:?}", thrown.class)
    })
}

/// `new ExpectedError($o->expectError, $entityMap)`: checks the types.
pub fn check_expected_error(o: &PhpArray) -> Checked {
    optional(o, "isError", boolean)?.map_or(Ok(()), |value| {
        check(value, || "isError is not true".to_owned())
    })?;
    optional(o, "isClientError", boolean)?;
    if o.get(&Key::from("isTimeoutError")).is_some() {
        return Err(Stop::Incomplete(
            "CSOT is not yet implemented (PHPC-1760)".to_owned(),
        ));
    }
    optional(o, "errorContains", string)?;
    optional(o, "errorCode", integer)?;
    optional(o, "errorCodeName", string)?;
    optional(o, "errorResponse", object)?;
    optional(o, "errorLabelsContain", strings)?;
    optional(o, "errorLabelsOmit", strings)?;
    optional(o, "writeErrors", object)?;
    optional(o, "writeConcernErrors", list)?;
    Ok(())
}

/// `ExpectedError::assert($e)`.
pub fn check_error(expected: &PhpArray, thrown: &Thrown, entities: &EntityMap) -> Checked {
    if let Some(is_client_error) = optional(expected, "isClientError", boolean)? {
        let original = match &thrown.previous {
            Some(previous)
                if is(thrown, exception::BULK_WRITE_EXCEPTION)
                    || is(thrown, exception::BULK_WRITE_COMMAND_EXCEPTION) =>
            {
                previous
            }
            _ => thrown,
        };
        check(
            is(original, exception::SERVER_EXCEPTION) != is_client_error,
            || format!("isClientError is not {is_client_error}: {thrown:?}"),
        )?;
    }
    if let Some(text) = optional(expected, "errorContains", string)? {
        let message = thrown.message.to_string_lossy().to_lowercase();
        check(message.contains(&text.to_lowercase()), || {
            format!("{message:?} does not contain {text:?}")
        })?;
    }
    if let Some(code) = optional(expected, "errorCode", integer)? {
        check_class(thrown, exception::SERVER_EXCEPTION)?;
        check(thrown.code == code, || {
            format!("The code is {}, not {code}: {thrown:?}", thrown.code)
        })?;
    }
    if let Some(name) = optional(expected, "errorCodeName", string)? {
        check_code_name(&name, thrown)?;
    }
    if let Some(response) = field(expected, "errorResponse") {
        let constraint = Matches::new(&response, Some(entities));
        constraint.check(
            &error_response(thrown)?,
            "the response of the error matches",
        )?;
    }
    for (name, contains) in [("errorLabelsOmit", false), ("errorLabelsContain", true)] {
        for label in optional(expected, name, strings)?.unwrap_or_default() {
            check_class(thrown, exception::RUNTIME_EXCEPTION)?;
            check(has_error_label(thrown, &label) == contains, || {
                format!("{name}: {label}: {thrown:?}")
            })?;
        }
    }
    if let Some(result) = expected.get(&Key::from("expectResult")) {
        let constraint = Matches::new(result, Some(entities));
        constraint.check(&partial_result(thrown)?, "the partial result matches")?;
    }
    if let Some(errors) = optional(expected, "writeErrors", object)? {
        check_errors(&errors, thrown, "writeErrors", entities)?;
    }
    if let Some(Value::Array(errors)) = field(expected, "writeConcernErrors") {
        check_errors(&errors, thrown, "writeConcernErrors", entities)?;
    }
    Ok(())
}

/// `assertCodeName($e)`.
fn check_code_name(name: &str, thrown: &Thrown) -> Checked {
    check_class(thrown, exception::SERVER_EXCEPTION)?;
    if is(thrown, exception::BULK_WRITE_EXCEPTION)
        || is(thrown, exception::EXECUTION_TIMEOUT_EXCEPTION)
    {
        let code = CODES.iter().find(|(known, _)| *known == name);
        return check(code.is_some_and(|(_, code)| *code == thrown.code), || {
            format!("The code {} is not {name}", thrown.code)
        });
    }
    check_class(thrown, exception::COMMAND_EXCEPTION)?;
    let reply = thrown
        .property("resultDocument")
        .map_or_else(PhpArray::new, to_array);
    let error = field(&reply, "writeConcernError").map_or(reply, |error| to_array(&error));
    let actual = optional(&error, "codeName", string)?;
    check(actual.as_deref() == Some(name), || {
        format!("The code name is {actual:?}, not {name}")
    })
}

/// The reply of the server that an exception has.
fn error_response(thrown: &Thrown) -> Checked<Value> {
    if is(thrown, exception::COMMAND_EXCEPTION) {
        return Ok(thrown
            .property("resultDocument")
            .cloned()
            .unwrap_or_default());
    }
    if is(thrown, exception::BULK_WRITE_COMMAND_EXCEPTION) {
        return Ok(thrown.property("errorReply").cloned().unwrap_or_default());
    }
    match property::<WriteResult>(thrown, "writeResult").map(WriteResult::error_replies) {
        Some([reply]) => Ok(reply.clone()),
        replies => fail(format!("One error reply expected, not {replies:?}")),
    }
}

fn partial_result(thrown: &Thrown) -> Checked<Value> {
    if is(thrown, exception::BULK_WRITE_COMMAND_EXCEPTION) {
        return property::<BulkWriteCommandResult>(thrown, "partialResult").map_or_else(
            || {
                Ok(thrown
                    .property("partialResult")
                    .cloned()
                    .unwrap_or_default())
            },
            |result| Ok(bulk_write_command_result(result)?),
        );
    }
    match property::<WriteResult>(thrown, "writeResult") {
        Some(result) => Ok(write_result(result)?),
        None => fail(format!("{} has no result", thrown.class)),
    }
}

/// `assertWriteErrors($writeErrors)` and
/// `assertWriteConcernErrors($writeConcernErrors)`.
fn check_errors(expected: &PhpArray, thrown: &Thrown, name: &str, entities: &EntityMap) -> Checked {
    check_class(thrown, exception::BULK_WRITE_COMMAND_EXCEPTION)?;
    let actual = match thrown.property(name) {
        Some(Value::Array(errors)) => errors.clone(),
        _ => PhpArray::new(),
    };
    check(actual.len() == expected.len(), || {
        format!("{name}: {} expected, not {}", expected.len(), actual.len())
    })?;
    for (index, expected) in expected {
        let Some(Value::Object(error)) = actual.get(index) else {
            return fail(format!("{name}: no error {}", string_key(index)));
        };
        let document = php_array![
            "code" => call(error, "getCode")?,
            "message" => call(error, "getMessage")?,
            "details" => call(error, "getInfo")?,
        ];
        if name == "writeErrors" {
            check(call(error, "getIndex")? == index.to_value(), || {
                format!("{name}: a wrong index of {}", string_key(index))
            })?;
        }
        Matches::new(expected, Some(entities)).check(&Value::Array(document), name)?;
    }
    Ok(())
}

fn call(object: &Object, method: &str) -> Checked<Value> {
    match object.call_method(method, &[]) {
        Some(result) => Ok(result?),
        None => fail(format!("{} has no {method}()", object.class())),
    }
}

/// The result document of a write (`ExpectedResult::prepare()`).
pub trait Described {
    /// The fields of an acknowledged result.
    fn fields(&self) -> Result<PhpArray, Thrown>;
    /// `isAcknowledged()`.
    fn acknowledged(&self) -> bool;
}

/// `ExpectedResult::prepare($value)`.
pub fn prepare(result: &impl Described) -> Result<Value, Thrown> {
    let mut fields = if result.acknowledged() {
        result.fields()?
    } else {
        PhpArray::new()
    };
    fields.insert("acknowledged", Value::Bool(result.acknowledged()));
    Ok(Value::Array(fields))
}

/// Defines [`Described`] of a result class by its counts.
macro_rules! described {
    ($($class:ident { $($name:literal => $method:ident),* $(; $extra:expr)? })*) => {$(
        impl Described for $class {
            fn fields(&self) -> Result<PhpArray, Thrown> {
                #[allow(unused_mut, reason = "only some classes have more fields")]
                let mut fields = php_array![$($name => Value::Int(self.$method()?)),*];
                $($extra(self, &mut fields)?;)?
                Ok(fields)
            }

            fn acknowledged(&self) -> bool {
                self.is_acknowledged()
            }
        }
    )*};
}

type More<T> = fn(&T, &mut PhpArray) -> Result<(), Thrown>;

/// Adds the identifiers of a list, as an object.
fn identifiers(fields: &mut PhpArray, name: &str, ids: &PhpArray) {
    fields.insert(name, StdClass::object(ids.clone()));
}

const WRITE_IDS: More<WriteResult> = |result, fields| {
    identifiers(fields, "upsertedIds", &result.upserted_ids()?);
    Ok(())
};

const BULK_IDS: More<BulkWriteResult> = |result, fields| {
    identifiers(fields, "upsertedIds", &result.upserted_ids()?);
    identifiers(fields, "insertedIds", result.inserted_ids());
    Ok(())
};

const MANY_IDS: More<InsertManyResult> = |result, fields| {
    identifiers(fields, "insertedIds", result.inserted_ids());
    Ok(())
};

const ONE_ID: More<InsertOneResult> = |result, fields| {
    fields.insert("insertedId", result.inserted_id().clone());
    Ok(())
};

const UPSERTED_ID: More<UpdateResult> = |result, fields| {
    fields.insert("upsertedId", result.upserted_id()?);
    Ok(())
};

/// The documents of a verbose client bulk write. No key and an empty
/// document are the same for the tests.
const VERBOSE: More<BulkWriteCommandResult> = |result, fields| {
    let results = [
        ("deleteResults", result.delete_results()?),
        ("insertResults", result.insert_results()?),
        ("updateResults", result.update_results()?),
    ];
    for (name, document) in results {
        if let Some(document) = document {
            fields.insert(name, Document::to_php(document, &TypeMap::default())?);
        }
    }
    Ok(())
};

described! {
    WriteResult {
        "deletedCount" => deleted_count, "insertedCount" => inserted_count,
        "matchedCount" => matched_count, "modifiedCount" => modified_count,
        "upsertedCount" => upserted_count; WRITE_IDS
    }
    BulkWriteResult {
        "deletedCount" => deleted_count, "insertedCount" => inserted_count,
        "matchedCount" => matched_count, "modifiedCount" => modified_count,
        "upsertedCount" => upserted_count; BULK_IDS
    }
    BulkWriteCommandResult {
        "deletedCount" => deleted_count, "insertedCount" => inserted_count,
        "matchedCount" => matched_count, "modifiedCount" => modified_count,
        "upsertedCount" => upserted_count; VERBOSE
    }
    DeleteResult { "deletedCount" => deleted_count }
    InsertManyResult { "insertedCount" => inserted_count; MANY_IDS }
    InsertOneResult { "insertedCount" => inserted_count; ONE_ID }
    UpdateResult {
        "matchedCount" => matched_count, "modifiedCount" => modified_count,
        "upsertedCount" => upserted_count; UPSERTED_ID
    }
}

fn bulk_write_command_result(result: &BulkWriteCommandResult) -> Result<Value, Thrown> {
    prepare(result)
}

fn write_result(result: &WriteResult) -> Result<Value, Thrown> {
    prepare(result)
}
