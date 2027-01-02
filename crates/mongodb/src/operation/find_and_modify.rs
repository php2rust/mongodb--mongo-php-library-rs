//! `MongoDB\Operation\FindAndModify` and its forms `FindOneAndDelete`,
//! `FindOneAndReplace` and `FindOneAndUpdate`: the `findAndModify`
//! command.
//!
//! Upstream: mongodb/mongodb src/Operation/FindAndModify.php src/Operation/FindOneAndDelete.php src/Operation/FindOneAndReplace.php src/Operation/FindOneAndUpdate.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::{Command, Manager};

use super::update::validate_replacement;
use super::{
    Check, check_write_concern_in_transaction, codec, encode, first_result, pick, result_property,
    to_object, unset_default_write_concern, unset_if_false, with_defaults, write_execute_options,
};
use crate::exception;
use crate::functions::{
    create_field_path_type_map, is_document, is_first_key_operator, is_pipeline, option,
};

/// `MongoDB\Operation\FindAndModify`: the `findAndModify` command.
#[derive(Debug, Clone)]
pub struct FindAndModify {
    database_name: String,
    collection_name: String,
    options: PhpArray,
}

/// `array_key_exists($name, $options) && ! is_bool(...)`.
fn check_present_bool(options: &PhpArray, name: &str) -> Result<(), Thrown> {
    match options.get(&Key::from(name)) {
        Some(value) if !matches!(value, Value::Bool(_)) => Err(exception::invalid_type(
            &format!("\"{name}\" option"),
            value,
            &["boolean"],
        )),
        _ => Ok(()),
    }
}

impl FindAndModify {
    /// `new FindAndModify($databaseName, $collectionName, $options)`:
    /// `remove` (default `false`) or an `update` document, and the
    /// command's other options.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let mut options = with_defaults(options, &[("remove", Value::Bool(false))]);
        let check = Check(&options);
        check.array("arrayFilters")?;
        check.boolean("bypassDocumentValidation")?;
        check.codec()?;
        check.document("collation")?;
        check.document("fields")?;
        check.document_or_string("hint")?;
        check.max_time_ms()?;
        check_present_bool(&options, "new")?;
        check.document("query")?;
        let remove = options
            .get(&Key::from("remove"))
            .cloned()
            .unwrap_or_default();
        let Value::Bool(remove) = remove else {
            return Err(exception::invalid_type(
                "\"remove\" option",
                &remove,
                &["boolean"],
            ));
        };
        check.session()?;
        check.document("sort")?;
        check.type_map()?;
        if let Some(update) = option(&options, "update")
            && !matches!(update, Value::Array(_) | Value::Object(_))
        {
            return Err(exception::invalid_type(
                "\"update\" option",
                update,
                &["array or object"],
            ));
        }
        check.write_concern()?;
        check_present_bool(&options, "upsert")?;
        check.document("let")?;
        unset_if_false(&mut options, "bypassDocumentValidation");
        if option(&options, "update").is_some() == remove {
            return Err(exception::invalid_argument(
                "The \"remove\" option must be true or an \"update\" document must be specified, but not both",
            ));
        }
        unset_default_write_concern(&mut options);
        Check(&options).codec_or_type_map()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            options,
        })
    }

    /// `createCommandDocument()`.
    fn command(&self) -> Result<PhpArray, Thrown> {
        let mut command =
            PhpArray::from_iter([("findAndModify", Value::from(self.collection_name.as_str()))]);
        if option(&self.options, "remove").is_some_and(Value::is_truthy) {
            command.insert("remove", Value::Bool(true));
        } else {
            for (key, value) in &pick(&self.options, &["new", "upsert"]) {
                command.insert(key.clone(), value.clone());
            }
        }
        for name in ["collation", "fields", "let", "query", "sort"] {
            if let Some(value) = option(&self.options, name) {
                command.insert(name, to_object(value));
            }
        }
        if let Some(update) = option(&self.options, "update") {
            let update = if is_pipeline(update, false)? {
                update.clone()
            } else {
                to_object(update)
            };
            command.insert("update", update);
        }
        for (key, value) in &pick(
            &self.options,
            &[
                "arrayFilters",
                "bypassDocumentValidation",
                "comment",
                "hint",
                "maxTimeMS",
            ],
        ) {
            command.insert(key.clone(), value.clone());
        }
        Ok(command)
    }

    /// `execute($server)`: the document before or after the change, or
    /// `null`.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let cursor = manager.execute_write_command(
            &self.database_name,
            &Command::new(&Value::Array(self.command()?), &PhpArray::new())?,
            &write_execute_options(&self.options),
        )?;
        if let Some(codec) = codec(&self.options) {
            cursor.set_parsed_type_map(TypeMap {
                root: Some(TypeMapEntry::Object),
                document: Some(TypeMapEntry::Bson),
                ..TypeMap::default()
            })?;
            return first_result(&cursor)?
                .and_then(|result| result_property(&result, "value"))
                .map_or(Ok(Value::Null), |value| codec.decode(&value));
        }
        if let Some(Value::Array(type_map)) = option(&self.options, "typeMap") {
            cursor.set_parsed_type_map(TypeMap::from_php(&create_field_path_type_map(
                type_map, "value",
            ))?)?;
        }
        Ok(first_result(&cursor)?
            .and_then(|result| result_property(&result, "value"))
            .unwrap_or_default())
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        self.command()
    }
}

/// `$prefix + $options` (the prefix wins).
fn prepend(prefix: &[(&str, Value)], options: &PhpArray) -> PhpArray {
    let mut merged: PhpArray = prefix
        .iter()
        .map(|(key, value)| (Key::from(*key), value.clone()))
        .collect();
    for (key, value) in options {
        if merged.get(key).is_none() {
            merged.insert(key.clone(), value.clone());
        }
    }
    merged
}

/// `projection` becomes `fields`; `returnDocument` becomes `new`.
fn rename_options(options: &PhpArray, return_document: bool) -> Result<PhpArray, Thrown> {
    let check = Check(options);
    check.document("projection")?;
    let mut options = options.clone();
    if return_document {
        if let Some(value) = options.get(&Key::from("returnDocument"))
            && !matches!(value, Value::Int(_))
        {
            return Err(exception::invalid_type(
                "\"returnDocument\" option",
                value,
                &["integer"],
            ));
        }
        if let Some(Value::Int(value)) = options.get(&Key::from("returnDocument")) {
            if *value != FindOneAndUpdate::RETURN_DOCUMENT_AFTER
                && *value != FindOneAndUpdate::RETURN_DOCUMENT_BEFORE
            {
                return Err(exception::invalid_argument(format!(
                    "Invalid value for \"returnDocument\" option: {value}"
                )));
            }
            let new = *value == FindOneAndUpdate::RETURN_DOCUMENT_AFTER;
            options.insert("new", Value::Bool(new));
        }
    }
    if let Some(projection) = option(&options, "projection").cloned() {
        options.insert("fields", projection);
    }
    options.remove(&Key::from("projection"));
    if return_document {
        options.remove(&Key::from("returnDocument"));
    }
    Ok(options)
}

/// `MongoDB\Operation\FindOneAndDelete`.
#[derive(Debug, Clone)]
pub struct FindOneAndDelete(FindAndModify);

impl FindOneAndDelete {
    /// `new FindOneAndDelete($databaseName, $collectionName, $filter,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\FindOneAndDelete::__construct",
            3,
            "filter",
            filter,
        )?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        let options = rename_options(options, false)?;
        FindAndModify::new(
            database_name,
            collection_name,
            &prepend(
                &[("query", filter.clone()), ("remove", Value::Bool(true))],
                &options,
            ),
        )
        .map(Self)
    }

    /// `execute($server)`: the deleted document, or `null`.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        self.0.command_document()
    }
}

/// `MongoDB\Operation\FindOneAndReplace`.
#[derive(Debug, Clone)]
pub struct FindOneAndReplace(FindAndModify);

impl FindOneAndReplace {
    /// `FindOneAndReplace::RETURN_DOCUMENT_BEFORE`.
    pub const RETURN_DOCUMENT_BEFORE: i64 = 1;
    /// `FindOneAndReplace::RETURN_DOCUMENT_AFTER`.
    pub const RETURN_DOCUMENT_AFTER: i64 = 2;

    /// `new FindOneAndReplace($databaseName, $collectionName, $filter,
    /// $replacement, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\FindOneAndReplace::__construct",
            3,
            "filter",
            filter,
        )?;
        exception::document_argument(
            "MongoDB\\Operation\\FindOneAndReplace::__construct",
            4,
            "replacement",
            replacement,
        )?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        Check(options).codec()?;
        let options = rename_options(options, true)?;
        let replacement = validate_replacement(&encode(&options, replacement)?)?;
        FindAndModify::new(
            database_name,
            collection_name,
            &prepend(
                &[("query", filter.clone()), ("update", replacement)],
                &options,
            ),
        )
        .map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        self.0.command_document()
    }
}

/// `MongoDB\Operation\FindOneAndUpdate`.
#[derive(Debug, Clone)]
pub struct FindOneAndUpdate(FindAndModify);

impl FindOneAndUpdate {
    /// `FindOneAndUpdate::RETURN_DOCUMENT_BEFORE`.
    pub const RETURN_DOCUMENT_BEFORE: i64 = 1;
    /// `FindOneAndUpdate::RETURN_DOCUMENT_AFTER`.
    pub const RETURN_DOCUMENT_AFTER: i64 = 2;

    /// `new FindOneAndUpdate($databaseName, $collectionName, $filter,
    /// $update, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\FindOneAndUpdate::__construct",
            3,
            "filter",
            filter,
        )?;
        exception::document_argument(
            "MongoDB\\Operation\\FindOneAndUpdate::__construct",
            4,
            "update",
            update,
        )?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        if !is_first_key_operator(update)? && !is_pipeline(update, false)? {
            return Err(exception::invalid_argument(
                "Expected update operator(s) or non-empty pipeline for $update",
            ));
        }
        let options = rename_options(options, true)?;
        FindAndModify::new(
            database_name,
            collection_name,
            &prepend(
                &[("query", filter.clone()), ("update", update.clone())],
                &options,
            ),
        )
        .map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<Value, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        self.0.command_document()
    }
}
