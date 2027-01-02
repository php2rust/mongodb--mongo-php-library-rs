//! `MongoDB\Operation\Aggregate`: the `aggregate` command, as a cursor.
//!
//! Upstream: mongodb/mongodb src/Operation/Aggregate.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{Command, Manager, ReadPreference};

use super::{
    Check, check_read_concern_in_transaction, check_write_concern_in_transaction, pick,
    result_cursor, to_object, unset_default_read_concern, unset_default_write_concern,
    unset_if_false,
};
use crate::exception;
use crate::functions::{
    extract_read_preference_from_options, is_last_pipeline_operator_write, is_pipeline, option,
};
use crate::model::ResultCursor;

/// `MongoDB\Operation\Aggregate`: the `aggregate` command, as a cursor.
#[derive(Debug, Clone)]
pub struct Aggregate {
    database_name: String,
    collection_name: Option<String>,
    pipeline: PhpArray,
    options: PhpArray,
    is_write: bool,
}

impl Aggregate {
    /// `new Aggregate($databaseName, $collectionName, $pipeline,
    /// $options)`: a `None` collection aggregates the database.
    pub fn new(
        database_name: &str,
        collection_name: Option<&str>,
        pipeline: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if !is_pipeline(&Value::Array(pipeline.clone()), true)? {
            return Err(exception::invalid_argument(
                "$pipeline is not a valid aggregation pipeline",
            ));
        }
        let check = Check(options);
        check.boolean("allowDiskUse")?;
        check.integer("batchSize")?;
        check.boolean("bypassDocumentValidation")?;
        check.codec()?;
        check.document("collation")?;
        check.boolean("explain")?;
        check.document_or_string("hint")?;
        check.document("let")?;
        check.integer("maxAwaitTimeMS")?;
        check.max_time_ms()?;
        check.read_concern()?;
        check.read_preference()?;
        check.session()?;
        check.type_map()?;
        check.write_concern()?;
        check.codec_or_type_map()?;
        let mut options = options.clone();
        unset_if_false(&mut options, "bypassDocumentValidation");
        unset_default_read_concern(&mut options);
        unset_default_write_concern(&mut options);
        let explain = option(&options, "explain").is_some_and(Value::is_truthy);
        let is_write = is_last_pipeline_operator_write(pipeline)? && !explain;
        if is_write {
            options.remove(&Key::from("batchSize"));
        } else {
            options.remove(&Key::from("writeConcern"));
        }
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.map(str::to_owned),
            pipeline: pipeline.clone(),
            options,
            is_write,
        })
    }

    /// `createCommandDocument()`.
    fn command(&self) -> PhpArray {
        let mut command = PhpArray::from_iter([
            (
                "aggregate",
                self.collection_name
                    .as_deref()
                    .map_or(Value::Int(1), Value::from),
            ),
            ("pipeline", Value::Array(self.pipeline.clone())),
        ]);
        for (key, value) in &pick(
            &self.options,
            &[
                "allowDiskUse",
                "bypassDocumentValidation",
                "comment",
                "explain",
                "maxTimeMS",
            ],
        ) {
            command.insert(key.clone(), value.clone());
        }
        for name in ["collation", "let"] {
            if let Some(value) = option(&self.options, name) {
                command.insert(name, to_object(value));
            }
        }
        if let Some(hint) = option(&self.options, "hint") {
            let hint = if matches!(hint, Value::Array(_)) {
                to_object(hint)
            } else {
                hint.clone()
            };
            command.insert("hint", hint);
        }
        let cursor = option(&self.options, "batchSize").map_or_else(
            || StdClass::object(PhpArray::new()),
            |size| Value::Array(PhpArray::from_iter([("batchSize", size.clone())])),
        );
        command.insert("cursor", cursor);
        command
    }

    /// `execute($server)`: a cursor, with the `codec` or the `typeMap`
    /// option applied.
    /// A server without Atlas Search throws `SearchNotSupportedException`
    /// for a search stage.
    pub fn execute(&self, manager: &Manager) -> Result<ResultCursor, Thrown> {
        check_read_concern_in_transaction(&self.options)?;
        check_write_concern_in_transaction(&self.options)?;
        let command = Command::new(
            &Value::Array(self.command()),
            &pick(&self.options, &["maxAwaitTimeMS"]),
        )?;
        let options = pick(
            &self.options,
            &["readConcern", "readPreference", "session", "writeConcern"],
        );
        let result = if !self.is_write {
            manager.execute_read_command(&self.database_name, &command, &options)
        } else if manager.is_secondary()?
            || extract_read_preference_from_options(&options)
                .is_some_and(|preference| preference.mode() != ReadPreference::PRIMARY)
        {
            // `executeReadWriteCommand()` ignores the read preference.
            manager.execute_command(&self.database_name, &command, &options)
        } else {
            manager.execute_read_write_command(&self.database_name, &command, &options)
        };
        let cursor = result.map_err(|thrown| {
            if exception::is_search_not_supported_error(&thrown) {
                exception::search_not_supported(thrown)
            } else {
                thrown
            }
        })?;
        result_cursor(cursor, &self.options)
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
