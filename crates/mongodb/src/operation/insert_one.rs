//! `MongoDB\Operation\InsertOne`: one document, inserted with the `insert`
//! command.
//!
//! Upstream: mongodb/mongodb src/Operation/InsertOne.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWrite, Manager};

use super::{
    Check, check_write_concern_in_transaction, encode, pick, unset_default_write_concern,
    unset_if_false, write_execute_options,
};
use crate::functions::{create_namespace, is_document};
use crate::{InsertOneResult, exception};

/// `MongoDB\Operation\InsertOne`: one document, inserted with the `insert`
/// command.
#[derive(Debug, Clone)]
pub struct InsertOne {
    namespace: String,
    document: Value,
    options: PhpArray,
}

impl InsertOne {
    /// `new InsertOne($databaseName, $collectionName, $document,
    /// $options)`: `bypassDocumentValidation`, `codec`, `comment`,
    /// `session` and `writeConcern`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        document: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\InsertOne::__construct",
            3,
            "document",
            document,
        )?;
        let namespace = create_namespace(database_name, collection_name)?;
        let check = Check(options);
        check.boolean("bypassDocumentValidation")?;
        check.codec()?;
        check.session()?;
        check.write_concern()?;
        let mut options = options.clone();
        unset_if_false(&mut options, "bypassDocumentValidation");
        unset_default_write_concern(&mut options);
        let document = encode(&options, document)?;
        if !is_document(&document) {
            return Err(exception::expected_document_type("$document", &document));
        }
        Ok(Self {
            namespace,
            document,
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<InsertOneResult, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut bulk = BulkWrite::new(&pick(
            &self.options,
            &["bypassDocumentValidation", "comment"],
        ))?;
        let inserted_id = bulk.insert(&self.document)?;
        let write_result = manager.execute_bulk_write(
            &self.namespace,
            &bulk,
            &write_execute_options(&self.options),
        )?;
        Ok(InsertOneResult::new(write_result, inserted_id))
    }
}
