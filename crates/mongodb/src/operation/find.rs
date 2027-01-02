//! `MongoDB\Operation\Find`: the `find` command, as a cursor.
//!
//! Upstream: mongodb/mongodb src/Operation/Find.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{Manager, Query};

use super::{
    Check, check_read_concern_in_transaction, pick, result_cursor, to_object,
    unset_default_read_concern,
};
use crate::exception;
use crate::functions::{create_namespace, is_document, option};
use crate::model::ResultCursor;

/// `MongoDB\Operation\Find`: the `find` command, as a cursor.
#[derive(Debug, Clone)]
pub struct Find {
    namespace: String,
    collection_name: String,
    filter: Value,
    options: PhpArray,
}

impl Find {
    /// `Find::NON_TAILABLE`.
    pub const NON_TAILABLE: i64 = 1;
    /// `Find::TAILABLE`.
    pub const TAILABLE: i64 = 2;
    /// `Find::TAILABLE_AWAIT`.
    pub const TAILABLE_AWAIT: i64 = 3;

    /// `new Find($databaseName, $collectionName, $filter, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument("MongoDB\\Operation\\Find::__construct", 3, "filter", filter)?;
        let namespace = create_namespace(database_name, collection_name)?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        let check = Check(options);
        check.boolean("allowDiskUse")?;
        check.boolean("allowPartialResults")?;
        check.integer("batchSize")?;
        check.codec()?;
        check.document("collation")?;
        if let Some(cursor_type) = option(options, "cursorType") {
            let Value::Int(cursor_type) = cursor_type else {
                return Err(exception::invalid_type(
                    "\"cursorType\" option",
                    cursor_type,
                    &["integer"],
                ));
            };
            if ![Self::NON_TAILABLE, Self::TAILABLE, Self::TAILABLE_AWAIT].contains(cursor_type) {
                return Err(exception::invalid_argument(format!(
                    "Invalid value for \"cursorType\" option: {cursor_type}"
                )));
            }
        }
        check.document_or_string("hint")?;
        check.integer("limit")?;
        check.document("max")?;
        check.integer("maxAwaitTimeMS")?;
        check.max_time_ms()?;
        check.document("min")?;
        check.boolean("noCursorTimeout")?;
        check.document("projection")?;
        check.read_concern()?;
        check.read_preference()?;
        check.boolean("returnKey")?;
        check.session()?;
        check.boolean("showRecordId")?;
        check.integer("skip")?;
        check.document("sort")?;
        check.type_map()?;
        check.document("let")?;
        check.codec_or_type_map()?;
        let mut options = options.clone();
        unset_default_read_concern(&mut options);
        Ok(Self {
            namespace,
            collection_name: collection_name.to_owned(),
            filter: filter.clone(),
            options,
        })
    }

    /// `createQueryOptions()`.
    fn query_options(&self) -> PhpArray {
        let mut options = PhpArray::new();
        match option(&self.options, "cursorType") {
            Some(Value::Int(Self::TAILABLE)) => options.insert("tailable", Value::Bool(true)),
            Some(Value::Int(Self::TAILABLE_AWAIT)) => {
                options.insert("tailable", Value::Bool(true));
                options.insert("awaitData", Value::Bool(true));
            }
            _ => {}
        }
        for (key, value) in &pick(
            &self.options,
            &[
                "allowDiskUse",
                "allowPartialResults",
                "batchSize",
                "comment",
                "hint",
                "limit",
                "maxAwaitTimeMS",
                "maxTimeMS",
                "noCursorTimeout",
                "projection",
                "readConcern",
                "returnKey",
                "showRecordId",
                "skip",
                "sort",
            ],
        ) {
            options.insert(key.clone(), value.clone());
        }
        for name in ["collation", "let", "max", "min"] {
            if let Some(value) = option(&self.options, name) {
                options.insert(name, to_object(value));
            }
        }
        let limit = option(&options, "limit").cloned();
        if let (Some(Value::Int(limit)), Some(Value::Int(batch_size))) =
            (&limit, option(&options, "batchSize"))
            && limit == batch_size
        {
            let batch_size = batch_size + 1;
            options.insert("batchSize", Value::Int(batch_size));
        }
        if matches!(limit, Some(Value::Int(1))) {
            options.insert("singleBatch", Value::Bool(true));
        }
        options
    }

    /// `execute($server)`: a cursor, with the `codec` or the `typeMap`
    /// option applied.
    pub fn execute(&self, manager: &Manager) -> Result<ResultCursor, Thrown> {
        check_read_concern_in_transaction(&self.options)?;
        let query = Query::new(&self.filter, &self.query_options())?;
        let cursor = manager.execute_query(
            &self.namespace,
            &query,
            &pick(&self.options, &["readPreference", "session"]),
        )?;
        result_cursor(cursor, &self.options)
    }

    /// `getCommandDocument()`, for `explain`.
    pub fn command_document(&self) -> PhpArray {
        let mut command = PhpArray::from_iter([
            ("find", Value::from(self.collection_name.as_str())),
            ("filter", to_object(&self.filter)),
        ]);
        let mut options = self.query_options();
        options.remove(&Key::from("maxAwaitTimeMS"));
        for (key, value) in &options {
            if command.get(key).is_none() {
                command.insert(key.clone(), value.clone());
            }
        }
        command
    }
}
