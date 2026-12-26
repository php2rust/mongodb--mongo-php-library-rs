//! `MongoDB\Operation\CreateSearchIndexes`, `DropSearchIndex`,
//! `ListSearchIndexes` and `UpdateSearchIndex`: the commands for Atlas
//! Search indexes.
//!
//! Upstream: mongodb/mongodb src/Operation/CreateSearchIndexes.php src/Operation/DropSearchIndex.php
//! Upstream: mongodb/mongodb src/Operation/ListSearchIndexes.php src/Operation/UpdateSearchIndex.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, object, ops};
use php2rs_ext_mongodb::driver::{Cursor, Manager};
use php2rs_ext_mongodb::exception::{COMMAND_EXCEPTION, is_a};

use super::{
    Aggregate, first_result, intersect, option, pick, result_property, run_raw_command, to_object,
};
use crate::exception;
use crate::functions::is_document;
use crate::model::{CachingIterator, SearchIndexInput};

/// The server's `NamespaceNotFound` code.
const NAMESPACE_NOT_FOUND: i64 = 26;

/// Runs a search index command: a server without Atlas Search throws
/// `SearchNotSupportedException`.
fn run(
    manager: &Manager,
    database_name: &str,
    mut command: PhpArray,
    options: &PhpArray,
) -> Result<Cursor, Thrown> {
    for (key, value) in &pick(options, &["comment"]) {
        command.insert(key.clone(), value.clone());
    }
    run_raw_command(manager, database_name, command, &PhpArray::new()).map_err(|thrown| {
        if exception::is_search_not_supported_error(&thrown) {
            exception::search_not_supported(thrown)
        } else {
            thrown
        }
    })
}

fn check_name(name: &str) -> Result<(), Thrown> {
    if name.is_empty() {
        return Err(exception::invalid_argument("Index name cannot be empty"));
    }
    Ok(())
}

/// `MongoDB\Operation\CreateSearchIndexes`.
#[derive(Debug, Clone)]
pub struct CreateSearchIndexes {
    database_name: String,
    collection_name: String,
    indexes: Vec<SearchIndexInput>,
    options: PhpArray,
}

impl CreateSearchIndexes {
    /// `new CreateSearchIndexes($databaseName, $collectionName, $indexes,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        indexes: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if !indexes.is_list() {
            return Err(exception::invalid_argument("$indexes is not a list"));
        }
        let indexes = indexes
            .values()
            .enumerate()
            .map(|(position, index)| match index {
                Value::Array(index) => SearchIndexInput::new(index.clone()),
                other => Err(exception::invalid_type(
                    &format!("$indexes[{position}]"),
                    other,
                    &["array"],
                )),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            indexes,
            options: options.clone(),
        })
    }

    /// `execute($server)`: the names of the indexes.
    pub fn execute(&self, manager: &Manager) -> Result<Vec<String>, Thrown> {
        let indexes = self
            .indexes
            .iter()
            .map(|index| index.clone().object())
            .collect::<Vec<_>>();
        let command = PhpArray::from_iter([
            (
                "createSearchIndexes",
                Value::from(self.collection_name.as_str()),
            ),
            ("indexes", Value::Array(PhpArray::list(indexes))),
        ]);
        let cursor = run(manager, &self.database_name, command, &self.options)?;
        let created = first_result(&cursor)?
            .and_then(|result| result_property(&result, "indexesCreated"))
            .unwrap_or_default();
        // array_column($result->indexesCreated, 'name')
        object::to_array(&created)
            .values()
            .filter_map(|index| result_property(index, "name"))
            .map(|name| Ok(ops::to_string(&name)?.to_string_lossy().into_owned()))
            .collect()
    }
}

/// `MongoDB\Operation\DropSearchIndex`.
#[derive(Debug, Clone)]
pub struct DropSearchIndex {
    database_name: String,
    collection_name: String,
    name: String,
    options: PhpArray,
}

impl DropSearchIndex {
    /// `new DropSearchIndex($databaseName, $collectionName, $name,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        check_name(name)?;
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            name: name.to_owned(),
            options: options.clone(),
        })
    }

    /// `execute($server)`: a missing collection is not an error.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        let command = PhpArray::from_iter([
            (
                "dropSearchIndex",
                Value::from(self.collection_name.as_str()),
            ),
            ("name", Value::from(self.name.as_str())),
        ]);
        match run(manager, &self.database_name, command, &self.options) {
            Err(thrown)
                if !(is_a(&thrown.class, COMMAND_EXCEPTION)
                    && thrown.code == NAMESPACE_NOT_FOUND) =>
            {
                Err(thrown)
            }
            _ => Ok(()),
        }
    }
}

/// `MongoDB\Operation\ListSearchIndexes`.
#[derive(Debug, Clone)]
pub struct ListSearchIndexes(Aggregate);

impl ListSearchIndexes {
    /// `new ListSearchIndexes($databaseName, $collectionName, $options)`:
    /// `name`, and the options of the aggregation.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        match option(options, "name") {
            None => {}
            Some(Value::String(name)) if name.is_empty() => {
                return Err(exception::invalid_argument(
                    "\"name\" option cannot be empty",
                ));
            }
            Some(Value::String(_)) => {}
            Some(other) => {
                return Err(exception::invalid_type(
                    "\"name\" option",
                    other,
                    &["string"],
                ));
            }
        }
        let stage = PhpArray::from_iter([(
            "$listSearchIndexes",
            StdClass::object(intersect(options, &["name"])),
        )]);
        Aggregate::new(
            database_name,
            Some(collection_name),
            &PhpArray::list([Value::Array(stage)]),
            &intersect(
                options,
                &[
                    "batchSize",
                    "codec",
                    "collation",
                    "comment",
                    "maxTimeMS",
                    "readConcern",
                    "readPreference",
                    "session",
                    "typeMap",
                ],
            ),
        )
        .map(Self)
    }

    /// `execute($server)`: the indexes, which can be counted.
    pub fn execute(&self, manager: &Manager) -> Result<CachingIterator, Thrown> {
        CachingIterator::new(self.0.execute(manager)?.php_iterator())
    }
}

/// `MongoDB\Operation\UpdateSearchIndex`.
#[derive(Debug, Clone)]
pub struct UpdateSearchIndex {
    database_name: String,
    collection_name: String,
    name: String,
    definition: Value,
    options: PhpArray,
}

impl UpdateSearchIndex {
    /// `new UpdateSearchIndex($databaseName, $collectionName, $name,
    /// $definition, $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        name: &str,
        definition: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\UpdateSearchIndex::__construct",
            4,
            "definition",
            definition,
        )?;
        check_name(name)?;
        if !is_document(definition) {
            return Err(exception::expected_document_type("$definition", definition));
        }
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            name: name.to_owned(),
            definition: to_object(definition),
            options: options.clone(),
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        let command = PhpArray::from_iter([
            (
                "updateSearchIndex",
                Value::from(self.collection_name.as_str()),
            ),
            ("name", Value::from(self.name.as_str())),
            ("definition", self.definition.clone()),
        ]);
        run(manager, &self.database_name, command, &self.options).map(|_| ())
    }
}
