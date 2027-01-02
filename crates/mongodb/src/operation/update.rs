//! `MongoDB\Operation\Update` and its forms `UpdateOne`, `UpdateMany` and
//! `ReplaceOne`: the `update` command.
//!
//! Upstream: mongodb/mongodb src/Operation/Update.php src/Operation/UpdateOne.php src/Operation/UpdateMany.php src/Operation/ReplaceOne.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWrite, Manager};

use super::{
    Check, check_write_concern_in_transaction, encode, pick, to_object,
    unset_default_write_concern, unset_if_false, with_defaults, write_execute_options,
};
use crate::functions::{create_namespace, is_document, is_first_key_operator, is_pipeline, option};
use crate::{UpdateResult, exception};

/// `MongoDB\Operation\Update`: the `update` command.
#[derive(Debug, Clone)]
pub struct Update {
    namespace: String,
    collection_name: String,
    filter: Value,
    modification: Value,
    options: PhpArray,
}

impl Update {
    /// `new Update($databaseName, $collectionName, $filter, $update,
    /// $options)`: `arrayFilters`, `bypassDocumentValidation`,
    /// `collation`, `comment`, `hint`, `let`, `multi` (default `false`),
    /// `session`, `sort`, `upsert` (default `false`) and `writeConcern`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\Update::__construct",
            3,
            "filter",
            filter,
        )?;
        exception::document_argument(
            "MongoDB\\Operation\\Update::__construct",
            4,
            "update",
            update,
        )?;
        let namespace = create_namespace(database_name, collection_name)?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        let mut options = with_defaults(
            options,
            &[
                ("multi", Value::Bool(false)),
                ("upsert", Value::Bool(false)),
            ],
        );
        let check = Check(&options);
        check.array("arrayFilters")?;
        check.boolean("bypassDocumentValidation")?;
        check.document("collation")?;
        check.document_or_string("hint")?;
        let multi = options
            .get(&Key::from("multi"))
            .cloned()
            .unwrap_or_default();
        let Value::Bool(multi) = multi else {
            return Err(exception::invalid_type(
                "\"multi\" option",
                &multi,
                &["boolean"],
            ));
        };
        if multi && !is_first_key_operator(update)? && !is_pipeline(update, false)? {
            return Err(exception::invalid_argument(
                "\"multi\" option cannot be true unless $update has update operator(s) or non-empty pipeline",
            ));
        }
        check.session()?;
        let upsert = options
            .get(&Key::from("upsert"))
            .cloned()
            .unwrap_or_default();
        if !matches!(upsert, Value::Bool(_)) {
            return Err(exception::invalid_type(
                "\"upsert\" option",
                &upsert,
                &["boolean"],
            ));
        }
        check.write_concern()?;
        check.document("let")?;
        check.document("sort")?;
        if option(&options, "sort").is_some() && multi {
            return Err(exception::invalid_argument(
                "\"sort\" option cannot be used with multi-document updates",
            ));
        }
        unset_if_false(&mut options, "bypassDocumentValidation");
        unset_default_write_concern(&mut options);
        Ok(Self {
            namespace,
            collection_name: collection_name.to_owned(),
            filter: filter.clone(),
            modification: update.clone(),
            options,
        })
    }

    /// `createUpdateOptions()`.
    fn update_options(&self) -> PhpArray {
        let mut options = pick(&self.options, &["multi", "upsert", "arrayFilters", "hint"]);
        for name in ["collation", "sort"] {
            if let Some(value) = option(&self.options, name) {
                options.insert(name, to_object(value));
            }
        }
        options
    }

    /// `createBulkWriteOptions()`.
    fn bulk_write_options(&self) -> PhpArray {
        let mut options = pick(&self.options, &["bypassDocumentValidation", "comment"]);
        if let Some(let_) = option(&self.options, "let") {
            options.insert("let", to_object(let_));
        }
        options
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<UpdateResult, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut bulk = BulkWrite::new(&self.bulk_write_options())?;
        bulk.update(&self.filter, &self.modification, &self.update_options())?;
        let write_result = manager.execute_bulk_write(
            &self.namespace,
            &bulk,
            &write_execute_options(&self.options),
        )?;
        Ok(UpdateResult::new(write_result))
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        let update = if is_pipeline(&self.modification, false)? {
            self.modification.clone()
        } else {
            to_object(&self.modification)
        };
        let mut statement = PhpArray::from_iter([("q", to_object(&self.filter)), ("u", update)]);
        for (key, value) in &self.update_options() {
            statement.insert(key.clone(), value.clone());
        }
        let mut command = PhpArray::from_iter([
            ("update", Value::from(self.collection_name.as_str())),
            (
                "updates",
                Value::Array(PhpArray::list([Value::Array(statement)])),
            ),
        ]);
        if let Some(bypass) = option(&self.options, "bypassDocumentValidation") {
            command.insert("bypassDocumentValidation", bypass.clone());
        }
        Ok(command)
    }
}

/// `['multi' => $multi] + $options`.
fn with_multi(options: &PhpArray, multi: bool) -> PhpArray {
    let mut merged = PhpArray::from_iter([("multi", Value::Bool(multi))]);
    for (key, value) in options {
        if *key.bytes() != *b"multi" {
            merged.insert(key.clone(), value.clone());
        }
    }
    merged
}

/// Requires `$update` to be update operators or a non-empty pipeline.
fn check_update(update: &Value) -> Result<(), Thrown> {
    if !is_first_key_operator(update)? && !is_pipeline(update, false)? {
        return Err(exception::invalid_argument(
            "Expected update operator(s) or non-empty pipeline for $update",
        ));
    }
    Ok(())
}

/// `MongoDB\Operation\UpdateOne`: the first matching document.
#[derive(Debug, Clone)]
pub struct UpdateOne(Update);

impl UpdateOne {
    /// `new UpdateOne($databaseName, $collectionName, $filter, $update,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\UpdateOne::__construct",
            3,
            "filter",
            filter,
        )?;
        exception::document_argument(
            "MongoDB\\Operation\\UpdateOne::__construct",
            4,
            "update",
            update,
        )?;
        check_update(update)?;
        Update::new(
            database_name,
            collection_name,
            filter,
            update,
            &with_multi(options, false),
        )
        .map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<UpdateResult, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        self.0.command_document()
    }
}

/// `MongoDB\Operation\UpdateMany`: every matching document.
#[derive(Debug, Clone)]
pub struct UpdateMany(Update);

impl UpdateMany {
    /// `new UpdateMany($databaseName, $collectionName, $filter, $update,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\UpdateMany::__construct",
            3,
            "filter",
            filter,
        )?;
        exception::document_argument(
            "MongoDB\\Operation\\UpdateMany::__construct",
            4,
            "update",
            update,
        )?;
        check_update(update)?;
        Update::new(
            database_name,
            collection_name,
            filter,
            update,
            &with_multi(options, true),
        )
        .map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<UpdateResult, Thrown> {
        self.0.execute(manager)
    }

    /// `getCommandDocument()`.
    pub fn command_document(&self) -> Result<PhpArray, Thrown> {
        self.0.command_document()
    }
}

/// `MongoDB\Operation\ReplaceOne`: the first matching document replaced.
#[derive(Debug, Clone)]
pub struct ReplaceOne(Update);

impl ReplaceOne {
    /// `new ReplaceOne($databaseName, $collectionName, $filter,
    /// $replacement, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\ReplaceOne::__construct",
            3,
            "filter",
            filter,
        )?;
        exception::document_argument(
            "MongoDB\\Operation\\ReplaceOne::__construct",
            4,
            "replacement",
            replacement,
        )?;
        let check = Check(options);
        check.codec()?;
        check.codec_or_type_map()?;
        let replacement = validate_replacement(&encode(options, replacement)?)?;
        Update::new(
            database_name,
            collection_name,
            filter,
            &replacement,
            &with_multi(options, false),
        )
        .map(Self)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<UpdateResult, Thrown> {
        self.0.execute(manager)
    }
}

/// `validateReplacement()`: a document whose first key is not an
/// operator, and not a pipeline.
pub fn validate_replacement(replacement: &Value) -> Result<Value, Thrown> {
    if !is_document(replacement) {
        return Err(exception::expected_document_type(
            "$replacement",
            replacement,
        ));
    }
    let replacement = match replacement {
        Value::Array(array) if array.is_empty() => to_object(replacement),
        other => other.clone(),
    };
    if is_first_key_operator(&replacement)? {
        return Err(exception::invalid_argument(
            "First key in $replacement is an update operator",
        ));
    }
    if is_pipeline(&replacement, true)? {
        return Err(exception::invalid_argument(
            "$replacement is an update pipeline",
        ));
    }
    Ok(replacement)
}
