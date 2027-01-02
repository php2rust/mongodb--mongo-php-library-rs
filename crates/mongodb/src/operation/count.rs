//! `MongoDB\Operation\Count`: the `count` command.
//!
//! Upstream: mongodb/mongodb src/Operation/Count.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{Command, Manager};

use super::{
    Check, check_read_concern_in_transaction, count_n, first_result, hint_value, pick,
    read_execute_options, to_object, unset_default_read_concern,
};
use crate::exception;
use crate::functions::{is_document, option};

/// `MongoDB\Operation\Count`: the `count` command.
#[derive(Debug, Clone)]
pub struct Count {
    database_name: String,
    collection_name: String,
    filter: Value,
    options: PhpArray,
}

impl Count {
    /// `new Count($databaseName, $collectionName, $filter, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\Count::__construct",
            3,
            "filter",
            filter,
        )?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        let check = Check(options);
        check.document("collation")?;
        check.document_or_string("hint")?;
        check.integer("limit")?;
        check.max_time_ms()?;
        check.read_concern()?;
        check.read_preference()?;
        check.session()?;
        check.integer("skip")?;
        let mut options = options.clone();
        unset_default_read_concern(&mut options);
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            filter: filter.clone(),
            options,
        })
    }

    /// `createCommandDocument()`.
    fn command(&self) -> PhpArray {
        let mut command =
            PhpArray::from_iter([("count", Value::from(self.collection_name.as_str()))]);
        if !matches!(&self.filter, Value::Array(filter) if filter.is_empty()) {
            command.insert("query", to_object(&self.filter));
        }
        if let Some(collation) = option(&self.options, "collation") {
            command.insert("collation", to_object(collation));
        }
        if let Some(hint) = option(&self.options, "hint") {
            command.insert("hint", hint_value(hint));
        }
        for (key, value) in &pick(&self.options, &["comment", "limit", "maxTimeMS", "skip"]) {
            command.insert(key.clone(), value.clone());
        }
        command
    }

    /// `execute($server)`: the count.
    pub fn execute(&self, manager: &Manager) -> Result<i64, Thrown> {
        check_read_concern_in_transaction(&self.options)?;
        let cursor = manager.execute_read_command(
            &self.database_name,
            &Command::new(&Value::Array(self.command()), &PhpArray::new())?,
            &read_execute_options(&self.options),
        )?;
        count_n(first_result(&cursor)?.as_ref())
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
