//! `MongoDB\Operation\Distinct`: the `distinct` command.
//!
//! Upstream: mongodb/mongodb src/Operation/Distinct.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::TypeMap;
use php2rs_ext_mongodb::driver::{Command, Manager};

use super::{
    Check, check_read_concern_in_transaction, first_result, hint_value, pick, read_execute_options,
    result_property, to_object, unset_default_read_concern,
};
use crate::exception;
use crate::functions::{create_field_path_type_map, is_document, option};

/// `MongoDB\Operation\Distinct`: the `distinct` command.
#[derive(Debug, Clone)]
pub struct Distinct {
    database_name: String,
    collection_name: String,
    field_name: String,
    filter: Value,
    options: PhpArray,
}

impl Distinct {
    /// `new Distinct($databaseName, $collectionName, $fieldName, $filter,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        field_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\Distinct::__construct",
            4,
            "filter",
            filter,
        )?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        let check = Check(options);
        check.document("collation")?;
        check.document_or_string("hint")?;
        check.max_time_ms()?;
        check.read_concern()?;
        check.read_preference()?;
        check.session()?;
        check.type_map()?;
        let mut options = options.clone();
        unset_default_read_concern(&mut options);
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            field_name: field_name.to_owned(),
            filter: filter.clone(),
            options,
        })
    }

    /// `createCommandDocument()`.
    fn command(&self) -> PhpArray {
        let mut command = PhpArray::from_iter([
            ("distinct", Value::from(self.collection_name.as_str())),
            ("key", Value::from(self.field_name.as_str())),
        ]);
        if !matches!(&self.filter, Value::Array(filter) if filter.is_empty()) {
            command.insert("query", to_object(&self.filter));
        }
        if let Some(collation) = option(&self.options, "collation") {
            command.insert("collation", to_object(collation));
        }
        if let Some(hint) = option(&self.options, "hint") {
            command.insert("hint", hint_value(hint));
        }
        for (key, value) in &pick(&self.options, &["comment", "maxTimeMS"]) {
            command.insert(key.clone(), value.clone());
        }
        command
    }

    /// `execute($server)`: the distinct values.
    pub fn execute(&self, manager: &Manager) -> Result<PhpArray, Thrown> {
        check_read_concern_in_transaction(&self.options)?;
        let cursor = manager.execute_read_command(
            &self.database_name,
            &Command::new(&Value::Array(self.command()), &PhpArray::new())?,
            &read_execute_options(&self.options),
        )?;
        if let Some(Value::Array(type_map)) = option(&self.options, "typeMap") {
            cursor.set_parsed_type_map(TypeMap::from_php(&create_field_path_type_map(
                type_map, "values.$",
            ))?)?;
        }
        match first_result(&cursor)?.and_then(|result| result_property(&result, "values")) {
            Some(Value::Array(values)) => Ok(values),
            _ => Err(exception::unexpected_value(
                "distinct command did not return a \"values\" array",
            )),
        }
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> PhpArray {
        let mut command = self.command();
        if let Some(concern) = option(&self.options, "readConcern") {
            command.insert("readConcern", concern.clone());
        }
        command
    }
}
