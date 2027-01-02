//! `MongoDB\Operation\Delete` and its forms `DeleteOne` and `DeleteMany`:
//! the `delete` command.
//!
//! Upstream: mongodb/mongodb src/Operation/Delete.php src/Operation/DeleteOne.php src/Operation/DeleteMany.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWrite, Manager};

use super::{
    Check, check_write_concern_in_transaction, pick, to_object, unset_default_write_concern,
    write_execute_options,
};
use crate::functions::{create_namespace, is_document, option};
use crate::{DeleteResult, exception};

/// `MongoDB\Operation\Delete`: the `delete` command.
#[derive(Debug, Clone)]
pub struct Delete {
    namespace: String,
    collection_name: String,
    filter: Value,
    limit: i64,
    options: PhpArray,
}

impl Delete {
    /// `new Delete($databaseName, $collectionName, $filter, $limit,
    /// $options)`: `limit` 1 deletes one document, 0 all; options
    /// `collation`, `comment`, `hint`, `let`, `session` and
    /// `writeConcern`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        limit: i64,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\Delete::__construct",
            3,
            "filter",
            filter,
        )?;
        let namespace = create_namespace(database_name, collection_name)?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        if limit != 0 && limit != 1 {
            return Err(exception::invalid_argument("$limit must be 0 or 1"));
        }
        let check = Check(options);
        check.document("collation")?;
        check.document_or_string("hint")?;
        check.session()?;
        check.write_concern()?;
        check.document("let")?;
        let mut options = options.clone();
        unset_default_write_concern(&mut options);
        Ok(Self {
            namespace,
            collection_name: collection_name.to_owned(),
            filter: filter.clone(),
            limit,
            options,
        })
    }

    /// `createDeleteOptions()`.
    fn delete_options(&self) -> PhpArray {
        let mut options = PhpArray::from_iter([("limit", Value::Int(self.limit))]);
        if let Some(collation) = option(&self.options, "collation") {
            options.insert("collation", to_object(collation));
        }
        if let Some(hint) = option(&self.options, "hint") {
            options.insert("hint", hint.clone());
        }
        options
    }

    /// `createBulkWriteOptions()`.
    fn bulk_write_options(&self) -> PhpArray {
        let mut options = pick(&self.options, &["comment"]);
        if let Some(let_) = option(&self.options, "let") {
            options.insert("let", to_object(let_));
        }
        options
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<DeleteResult, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut bulk = BulkWrite::new(&self.bulk_write_options())?;
        bulk.delete(&self.filter, &self.delete_options())?;
        let write_result = manager.execute_bulk_write(
            &self.namespace,
            &bulk,
            &write_execute_options(&self.options),
        )?;
        Ok(DeleteResult::new(write_result))
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> PhpArray {
        let mut statement = PhpArray::from_iter([("q", to_object(&self.filter))]);
        for (key, value) in &self.delete_options() {
            statement.insert(key.clone(), value.clone());
        }
        let mut command = PhpArray::from_iter([
            ("delete", Value::from(self.collection_name.as_str())),
            (
                "deletes",
                Value::Array(PhpArray::list([Value::Array(statement)])),
            ),
        ]);
        if let Some(comment) = option(&self.options, "comment") {
            command.insert("comment", comment.clone());
        }
        if let Some(let_) = option(&self.options, "let") {
            command.insert("let", to_object(let_));
        }
        command
    }
}

/// `MongoDB\Operation\DeleteOne`: the first matching document.
#[derive(Debug, Clone)]
pub struct DeleteOne(Delete);

impl DeleteOne {
    /// `new DeleteOne($databaseName, $collectionName, $filter, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\DeleteOne::__construct",
            3,
            "filter",
            filter,
        )?;
        Delete::new(database_name, collection_name, filter, 1, options).map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<DeleteResult, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> PhpArray {
        self.0.command_document()
    }
}

/// `MongoDB\Operation\DeleteMany`: every matching document.
#[derive(Debug, Clone)]
pub struct DeleteMany(Delete);

impl DeleteMany {
    /// `new DeleteMany($databaseName, $collectionName, $filter, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\DeleteMany::__construct",
            3,
            "filter",
            filter,
        )?;
        Delete::new(database_name, collection_name, filter, 0, options).map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<DeleteResult, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> PhpArray {
        self.0.command_document()
    }
}
