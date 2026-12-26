//! The operations (`MongoDB\Operation\*`) `Client`, `Database` and
//! `Collection` run: each checks its options when constructed, as
//! upstream does, and runs on a `Manager`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpObject, PhpString, Thrown, Value, object, ops,
};
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference, Session, WriteConcern};
use php2rs_ext_mongodb::{bson, driver};

use crate::exception;
use crate::functions::{is_document, is_in_transaction, option};

mod aggregate;
mod count;
mod count_documents;
mod create_collection;
mod create_indexes;
mod database_command;
mod delete;
mod distinct;
mod drop_collection;
mod drop_database;
mod drop_indexes;
mod estimated_document_count;
mod find;
mod find_and_modify;
mod find_one;
mod insert_many;
mod insert_one;
mod list_collections;
mod list_databases;
mod list_indexes;
mod rename_collection;
mod update;

pub use aggregate::Aggregate;
pub use count::Count;
pub use count_documents::CountDocuments;
pub use create_collection::CreateCollection;
pub use create_indexes::CreateIndexes;
pub use database_command::DatabaseCommand;
pub use delete::{Delete, DeleteMany, DeleteOne};
pub use distinct::Distinct;
pub use drop_collection::DropCollection;
pub use drop_database::DropDatabase;
pub use drop_indexes::DropIndexes;
pub use estimated_document_count::EstimatedDocumentCount;
pub use find::Find;
pub use find_and_modify::{FindAndModify, FindOneAndDelete, FindOneAndReplace, FindOneAndUpdate};
pub use find_one::FindOne;
pub use insert_many::InsertMany;
pub use insert_one::InsertOne;
pub use list_collections::{ListCollectionNames, ListCollections};
pub use list_databases::{ListDatabaseNames, ListDatabases};
pub use list_indexes::ListIndexes;
pub use rename_collection::RenameCollection;
pub use update::{ReplaceOne, Update, UpdateMany, UpdateOne};

/// The class name of `DocumentCodec`, which no port implements: a
/// `codec` option fails its type check.
const DOCUMENT_CODEC: &str = "MongoDB\\Codec\\DocumentCodec";

/// The option checks of the operation constructors, each the upstream
/// `if (isset($options[$name]) && ! is_x(...)) throw ...`.
pub(crate) struct Check<'a>(pub &'a PhpArray);

impl Check<'_> {
    fn check(
        &self,
        name: &str,
        valid: impl Fn(&Value) -> bool,
        expected: &[&str],
    ) -> Result<(), Thrown> {
        match option(self.0, name) {
            Some(value) if !valid(value) => Err(exception::invalid_type(
                &format!("\"{name}\" option"),
                value,
                expected,
            )),
            _ => Ok(()),
        }
    }

    /// `is_bool()`.
    pub fn boolean(&self, name: &str) -> Result<(), Thrown> {
        self.check(name, |value| matches!(value, Value::Bool(_)), &["boolean"])
    }

    /// `is_integer()`.
    pub fn integer(&self, name: &str) -> Result<(), Thrown> {
        self.check(name, |value| matches!(value, Value::Int(_)), &["integer"])
    }

    /// `is_string()`.
    pub fn string(&self, name: &str) -> Result<(), Thrown> {
        self.check(name, |value| matches!(value, Value::String(_)), &["string"])
    }

    /// `is_array()`.
    pub fn array(&self, name: &str) -> Result<(), Thrown> {
        self.check(name, |value| matches!(value, Value::Array(_)), &["array"])
    }

    /// `is_document()`, with `expectedDocumentType()`.
    pub fn document(&self, name: &str) -> Result<(), Thrown> {
        match option(self.0, name) {
            Some(value) if !is_document(value) => Err(exception::expected_document_type(
                &format!("\"{name}\" option"),
                value,
            )),
            _ => Ok(()),
        }
    }

    /// `is_string() || is_document()`, with
    /// `expectedDocumentOrStringType()`.
    pub fn document_or_string(&self, name: &str) -> Result<(), Thrown> {
        match option(self.0, name) {
            Some(value) if !matches!(value, Value::String(_)) && !is_document(value) => Err(
                exception::expected_document_or_string_type(&format!("\"{name}\" option"), value),
            ),
            _ => Ok(()),
        }
    }

    /// `instanceof $class`, for a driver class `T`.
    fn instance<T: PhpObject>(&self, name: &str, class: &str) -> Result<(), Thrown> {
        self.check(
            name,
            |value| matches!(value, Value::Object(object) if object.downcast_ref::<T>().is_some()),
            &[class],
        )
    }

    /// `instanceof Session`.
    pub fn session(&self) -> Result<(), Thrown> {
        self.instance::<Session>("session", Session::CLASS)
    }

    /// `instanceof WriteConcern`.
    pub fn write_concern(&self) -> Result<(), Thrown> {
        self.instance::<WriteConcern>("writeConcern", WriteConcern::CLASS)
    }

    /// `instanceof ReadConcern`.
    pub fn read_concern(&self) -> Result<(), Thrown> {
        self.instance::<ReadConcern>("readConcern", ReadConcern::CLASS)
    }

    /// `instanceof ReadPreference`.
    pub fn read_preference(&self) -> Result<(), Thrown> {
        self.instance::<ReadPreference>("readPreference", ReadPreference::CLASS)
    }

    /// `instanceof DocumentCodec`: always fails for a set codec.
    pub fn codec(&self) -> Result<(), Thrown> {
        self.check("codec", |_| false, &[DOCUMENT_CODEC])
    }

    /// `typeMap`, `is_array()`.
    pub fn type_map(&self) -> Result<(), Thrown> {
        self.array("typeMap")
    }

    /// `maxTimeMS`, `is_integer()`.
    pub fn max_time_ms(&self) -> Result<(), Thrown> {
        self.integer("maxTimeMS")
    }
}

/// `unset($options[$name])` when `isset($options[$name]) && !$options[$name]`.
pub(crate) fn unset_if_false(options: &mut PhpArray, name: &str) {
    if option(options, name).is_some_and(|value| !value.is_truthy()) {
        options.remove(&Key::from(name));
    }
}

/// `unset($options['writeConcern'])` when it is the default.
pub(crate) fn unset_default_write_concern(options: &mut PhpArray) {
    if write_concern(options).is_some_and(WriteConcern::is_default) {
        options.remove(&Key::from("writeConcern"));
    }
}

/// `unset($options['readConcern'])` when it is the default.
pub(crate) fn unset_default_read_concern(options: &mut PhpArray) {
    if read_concern(options).is_some_and(ReadConcern::is_default) {
        options.remove(&Key::from("readConcern"));
    }
}

/// `$options += $defaults`.
pub(crate) fn with_defaults(options: &PhpArray, defaults: &[(&str, Value)]) -> PhpArray {
    let mut options = options.clone();
    for (name, value) in defaults {
        if options.get(&Key::from(*name)).is_none() {
            options.insert(*name, value.clone());
        }
    }
    options
}

/// The `writeConcern` option.
pub(crate) fn write_concern(options: &PhpArray) -> Option<&WriteConcern> {
    match option(options, "writeConcern") {
        Some(Value::Object(object)) => object.downcast_ref::<WriteConcern>(),
        _ => None,
    }
}

/// The `readConcern` option.
pub(crate) fn read_concern(options: &PhpArray) -> Option<&ReadConcern> {
    match option(options, "readConcern") {
        Some(Value::Object(object)) => object.downcast_ref::<ReadConcern>(),
        _ => None,
    }
}

/// The options named `names` that are set, copied.
pub(crate) fn pick(options: &PhpArray, names: &[&str]) -> PhpArray {
    let mut picked = PhpArray::new();
    for name in names {
        if let Some(value) = option(options, name) {
            picked.insert(*name, value.clone());
        }
    }
    picked
}

/// `(object) $value`.
pub(crate) fn to_object(value: &Value) -> Value {
    match value {
        Value::Object(_) => value.clone(),
        other => StdClass::object(object::to_array(other)),
    }
}

/// The execute options of a read: `readConcern`, `readPreference` and
/// `session`.
pub(crate) fn read_execute_options(options: &PhpArray) -> PhpArray {
    pick(options, &["readConcern", "readPreference", "session"])
}

/// The execute options of a write: `session` and `writeConcern`.
pub(crate) fn write_execute_options(options: &PhpArray) -> PhpArray {
    pick(options, &["session", "writeConcern"])
}

/// The `typeMap` option, parsed.
pub(crate) fn type_map(options: &PhpArray) -> Result<Option<bson::TypeMap>, Thrown> {
    match option(options, "typeMap") {
        Some(Value::Array(type_map)) => bson::TypeMap::from_php(type_map).map(Some),
        _ => Ok(None),
    }
}

/// Throws `UnsupportedException::writeConcernNotSupportedInTransaction()`
/// when a write concern is set in a transaction.
pub(crate) fn check_write_concern_in_transaction(options: &PhpArray) -> Result<(), Thrown> {
    if is_in_transaction(options) && write_concern(options).is_some() {
        return Err(exception::write_concern_not_supported_in_transaction());
    }
    Ok(())
}

/// Throws `UnsupportedException::readConcernNotSupportedInTransaction()`
/// when a read concern is set in a transaction.
pub(crate) fn check_read_concern_in_transaction(options: &PhpArray) -> Result<(), Thrown> {
    if is_in_transaction(options) && read_concern(options).is_some() {
        return Err(exception::read_concern_not_supported_in_transaction());
    }
    Ok(())
}

/// `current($cursor->toArray())`: the first result, or `false` (here
/// `None`).
pub(crate) fn first_result(cursor: &driver::Cursor) -> Result<Option<Value>, Thrown> {
    Ok(cursor.to_array()?.into_iter().next())
}

/// `$result->$name` of an object result.
pub(crate) fn result_property(result: &Value, name: &str) -> Option<Value> {
    match result {
        Value::Object(object) => object
            .property(name.as_bytes())
            .filter(|value| !value.is_null()),
        _ => None,
    }
}

/// `(int) $result->n`, which must be numeric: the count of `count` and
/// `countDocuments`.
pub(crate) fn count_n(result: Option<&Value>) -> Result<i64, Thrown> {
    match result.and_then(|result| result_property(result, "n")) {
        Some(n @ (Value::Int(_) | Value::Float(_))) => Ok(ops::to_int(&n)),
        _ => Err(exception::unexpected_value(
            "count command did not return a numeric \"n\" value",
        )),
    }
}

/// `is_array($hint) ? (object) $hint : $hint`.
pub(crate) fn hint_value(hint: &Value) -> Value {
    if matches!(hint, Value::Array(_)) {
        to_object(hint)
    } else {
        hint.clone()
    }
}

/// `array_intersect_key($options, array_flip($names))`, in the options'
/// order.
pub(crate) fn intersect(options: &PhpArray, names: &[&str]) -> PhpArray {
    options
        .iter()
        .filter(|(key, _)| {
            key.as_str()
                .and_then(PhpString::to_str)
                .is_some_and(|key| names.contains(&key))
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// `$server->executeWriteCommand($databaseName, new Command($command),
/// $options)`: the reply's cursor.
pub(crate) fn run_command(
    manager: &driver::Manager,
    database_name: &str,
    command: PhpArray,
    execute_options: &PhpArray,
) -> Result<driver::Cursor, Thrown> {
    manager.execute_command(
        database_name,
        &driver::Command::new(&Value::Array(command), &PhpArray::new())?,
        execute_options,
    )
}
