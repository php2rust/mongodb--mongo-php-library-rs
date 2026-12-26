//! What stops a test, and typed access to the test files' values.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Util.php

use std::env;

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference, WriteConcern};

/// Why a test ends before its end.
#[derive(Debug)]
pub enum Stop {
    /// A failed assertion.
    Failure(String),
    /// The test cannot run on this server.
    Skipped(String),
    /// The runner does not support the test.
    Incomplete(String),
    /// An exception of the library.
    Thrown(Thrown),
}

impl From<Thrown> for Stop {
    fn from(thrown: Thrown) -> Self {
        Self::Thrown(thrown)
    }
}

/// The result of an action of the runner.
pub type Checked<T = ()> = Result<T, Stop>;

/// `Assert::fail($message)`.
pub fn fail<T>(message: impl Into<String>) -> Checked<T> {
    Err(Stop::Failure(message.into()))
}

/// `assertTrue($condition, $message)`.
pub fn check(condition: bool, message: impl FnOnce() -> String) -> Checked {
    if condition { Ok(()) } else { fail(message()) }
}

/// `static::getUri()`: `MONGODB_URI`, when the server tests run.
pub fn uri() -> Option<String> {
    env::var("MONGODB_URI").ok().filter(|uri| !uri.is_empty())
}

/// `$o->{$name}`, if it is set and not null.
pub fn field(o: &PhpArray, name: &str) -> Option<Value> {
    o.get(&Key::from(name))
        .filter(|value| !value.is_null())
        .cloned()
}

/// A string.
pub fn string(value: &Value) -> Checked<String> {
    match value {
        Value::String(text) => Ok(text.to_string_lossy().into_owned()),
        other => fail(format!("{} is not of type string", other.debug_type())),
    }
}

/// A boolean.
pub fn boolean(value: &Value) -> Checked<bool> {
    match value {
        Value::Bool(value) => Ok(*value),
        other => fail(format!("{} is not of type bool", other.debug_type())),
    }
}

/// An integer.
pub fn integer(value: &Value) -> Checked<i64> {
    match value {
        Value::Int(value) => Ok(*value),
        other => fail(format!("{} is not of type int", other.debug_type())),
    }
}

/// `$value instanceof $class`.
pub fn is_instance(value: &Value, class: &str) -> bool {
    matches!(value, Value::Object(object) if object.class() == class || object.instance_of(class))
}

/// The properties of a `stdClass` object.
pub fn object(value: &Value) -> Checked<PhpArray> {
    if is_instance(value, "stdClass") {
        Ok(to_array(value))
    } else {
        fail(format!("{} is not an object", value.debug_type()))
    }
}

/// The values of an array.
pub fn list(value: &Value) -> Checked<Vec<Value>> {
    match value {
        Value::Array(array) => Ok(array.values().cloned().collect()),
        other => fail(format!("{} is not of type array", other.debug_type())),
    }
}

/// A list of strings.
pub fn strings(value: &Value) -> Checked<Vec<String>> {
    list(value)?.iter().map(string).collect()
}

/// `$o->{$name}` with its type, if it is set.
pub fn optional<T>(
    o: &PhpArray,
    name: &str,
    convert: impl FnOnce(&Value) -> Checked<T>,
) -> Checked<Option<T>> {
    field(o, name).as_ref().map(convert).transpose()
}

/// `$o->{$name}` with its type.
pub fn required<T>(
    o: &PhpArray,
    name: &str,
    convert: impl FnOnce(&Value) -> Checked<T>,
) -> Checked<T> {
    optional(o, name, convert)?
        .map_or_else(|| fail(format!("\"{name}\" is missing")), |value| Ok(value))
}

/// Removes the argument `name`, which must be there.
pub fn take(arguments: &mut PhpArray, name: &str) -> Checked<Value> {
    arguments.remove(&Key::from(name)).map_or_else(
        || fail(format!("The operation has no argument \"{name}\"")),
        Ok,
    )
}

/// Removes the argument `name`, a document.
pub fn take_document(arguments: &mut PhpArray, name: &str) -> Checked<Value> {
    let value = take(arguments, name)?;
    object(&value).map(|_| value)
}

/// Removes the argument `name`, a string.
pub fn take_string(arguments: &mut PhpArray, name: &str) -> Checked<String> {
    string(&take(arguments, name)?)
}

/// `Util::assertHasOnlyKeys($o, $keys)`.
pub fn has_only_keys(o: &PhpArray, keys: &[&str]) -> Checked {
    for (key, _) in o {
        let key = string_key(key);
        check(keys.contains(&key.as_str()), || {
            format!("The key \"{key}\" is not one of {keys:?}")
        })?;
    }
    Ok(())
}

/// An array key as a string.
pub fn string_key(key: &Key) -> String {
    ops::to_string(&key.to_value()).map_or_else(
        |thrown| format!("{thrown:?}"),
        |key| key.to_string_lossy().into_owned(),
    )
}

/// The one entry of `o`.
pub fn single(o: &PhpArray) -> Checked<(String, Value)> {
    match o.into_iter().next() {
        Some((key, value)) if o.len() == 1 => Ok((string_key(key), value.clone())),
        _ => fail(format!("The document has {} keys, not 1", o.len())),
    }
}

fn read_concern(o: &Value) -> Checked<Value> {
    let o = object(o)?;
    has_only_keys(&o, &["level"])?;
    let level = required(&o, "level", string)?;
    Ok(ReadConcern::new(Some(&level)).object())
}

fn read_preference(o: &Value) -> Checked<Value> {
    let o = object(o)?;
    has_only_keys(&o, &["mode", "tagSets", "maxStalenessSeconds", "hedge"])?;
    let mode = required(&o, "mode", string)?;
    let tag_sets = match field(&o, "tagSets") {
        None => None,
        Some(Value::Array(sets)) => Some(sets),
        Some(other) => return fail(format!("tagSets is {}", other.debug_type())),
    };
    let mut options = PhpArray::new();
    if let Some(seconds) = optional(&o, "maxStalenessSeconds", integer)? {
        options.insert("maxStalenessSeconds", Value::Int(seconds));
    }
    if let Some(hedge) = field(&o, "hedge") {
        options.insert("hedge", hedge);
    }
    Ok(ReadPreference::with_options(&mode, tag_sets.as_ref(), &options)?.object())
}

fn write_concern(o: &Value) -> Checked<Value> {
    let o = object(o)?;
    has_only_keys(&o, &["w", "wtimeoutMS", "journal"])?;
    let w = field(&o, "w").unwrap_or(Value::Int(-2));
    let timeout = optional(&o, "wtimeoutMS", integer)?.unwrap_or(0);
    let journal = optional(&o, "journal", boolean)?;
    Ok(WriteConcern::new(&w, Some(timeout), journal)?.object())
}

/// `Util::prepareCommonOptions($options)`: makes the concerns and the read
/// preference.
pub fn prepare_common_options(mut options: PhpArray) -> Checked<PhpArray> {
    type Converter = fn(&Value) -> Checked<Value>;
    let converters: [(&str, Converter); 3] = [
        ("readConcern", read_concern),
        ("readPreference", read_preference),
        ("writeConcern", write_concern),
    ];
    for (name, convert) in converters {
        if let Some(value) = options.get(&Key::from(name)) {
            let value = convert(value)?;
            options.insert(name, value);
        }
    }
    Ok(options)
}
