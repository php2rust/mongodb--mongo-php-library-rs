//! `MongoDB\Operation\InsertMany`: documents inserted with the `insert`
//! command.
//!
//! Upstream: mongodb/mongodb src/Operation/InsertMany.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWrite, Manager};

use super::{
    Check, check_write_concern_in_transaction, encode, pick, unset_default_write_concern,
    unset_if_false, with_defaults, write_execute_options,
};
use crate::functions::{create_namespace, is_document};
use crate::{InsertManyResult, exception};

/// `MongoDB\Operation\InsertMany`: documents inserted with the `insert`
/// command.
#[derive(Debug, Clone)]
pub struct InsertMany {
    namespace: String,
    documents: Vec<Value>,
    options: PhpArray,
}

impl InsertMany {
    /// `new InsertMany($databaseName, $collectionName, $documents,
    /// $options)`: `bypassDocumentValidation`, `codec`, `comment`,
    /// `ordered` (default `true`), `session` and `writeConcern`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        documents: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let namespace = create_namespace(database_name, collection_name)?;
        let mut options = with_defaults(options, &[("ordered", Value::Bool(true))]);
        let check = Check(&options);
        check.boolean("bypassDocumentValidation")?;
        check.codec()?;
        let ordered = options
            .get(&Key::from("ordered"))
            .cloned()
            .unwrap_or_default();
        if !matches!(ordered, Value::Bool(_)) {
            return Err(exception::invalid_type(
                "\"ordered\" option",
                &ordered,
                &["boolean"],
            ));
        }
        check.session()?;
        check.write_concern()?;
        unset_if_false(&mut options, "bypassDocumentValidation");
        unset_default_write_concern(&mut options);
        if documents.is_empty() {
            return Err(exception::invalid_argument("$documents is empty"));
        }
        if !documents.is_list() {
            return Err(exception::invalid_argument("$documents is not a list"));
        }
        let mut encoded = Vec::with_capacity(documents.len());
        for (index, document) in documents.values().enumerate() {
            let document = encode(&options, document)?;
            if !is_document(&document) {
                return Err(exception::expected_document_type(
                    &format!("$documents[{index}]"),
                    &document,
                ));
            }
            encoded.push(document);
        }
        Ok(Self {
            namespace,
            documents: encoded,
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<crate::InsertManyResult, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut bulk = BulkWrite::new(&pick(
            &self.options,
            &["ordered", "bypassDocumentValidation", "comment"],
        ))?;
        let mut inserted_ids = PhpArray::new();
        for (index, document) in self.documents.iter().enumerate() {
            let id = bulk.insert(document)?;
            inserted_ids.insert(i64::try_from(index).unwrap_or(i64::MAX), id);
        }
        let write_result = manager.execute_bulk_write(
            &self.namespace,
            &bulk,
            &write_execute_options(&self.options),
        )?;
        Ok(InsertManyResult::new(write_result, inserted_ids))
    }
}
