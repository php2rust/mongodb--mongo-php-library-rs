//! `MongoDB\ClientBulkWrite`: builds the writes of `Client::bulkWrite()`
//! with the namespace, encoder and codec of a collection.
//!
//! Upstream: mongodb/mongodb src/ClientBulkWrite.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWriteCommand, Manager};

use crate::codec::DocumentCodecObject;
use crate::functions::{builder_encode, is_first_key_operator, is_pipeline, option};
use crate::operation::{Check, with_defaults};
use crate::{Collection, exception};

/// `MongoDB\ClientBulkWrite`: the writes are added in place, and
/// [`with_collection`](Self::with_collection) shares them.
#[derive(Debug, Clone)]
pub struct ClientBulkWrite {
    command: BulkWriteCommand,
    manager: Manager,
    namespace: String,
    builder_encoder: Value,
    codec: Option<DocumentCodecObject>,
}

impl ClientBulkWrite {
    fn new(command: BulkWriteCommand, collection: &Collection) -> Self {
        Self {
            command,
            manager: collection.manager().clone(),
            namespace: collection.namespace(),
            builder_encoder: collection.builder_encoder().clone(),
            codec: collection.codec().cloned(),
        }
    }

    /// `ClientBulkWrite::createWithCollection($collection, $options)`.
    pub fn create_with_collection(
        collection: &Collection,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let options = with_defaults(options, &[("ordered", Value::Bool(true))]);
        let check = Check(&options);
        check.boolean("bypassDocumentValidation")?;
        check.document("let")?;
        if option(&options, "ordered").is_none() {
            return Err(exception::invalid_type(
                "\"ordered\" option",
                &Value::Null,
                &["boolean"],
            ));
        }
        check.boolean("ordered")?;
        check.boolean("verboseResults")?;
        Ok(Self::new(BulkWriteCommand::new(&options)?, collection))
    }

    /// `$bulkWriteCommand`.
    pub const fn bulk_write_command(&self) -> &BulkWriteCommand {
        &self.command
    }

    fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        builder_encode(Some(&self.builder_encoder), value)
    }

    fn encode_document(&self, document: &Value) -> Result<Value, Thrown> {
        self.codec
            .as_ref()
            .map_or_else(|| Ok(document.clone()), |codec| codec.encode(document))
    }

    /// `deleteMany($filter, $options)`.
    pub fn delete_many(&self, filter: &Value, options: &PhpArray) -> Result<&Self, Thrown> {
        let filter = self.encode(filter)?;
        check_filter_options(options)?;
        self.command
            .delete_many(&self.namespace, &filter, options)?;
        Ok(self)
    }

    /// `deleteOne($filter, $options)`.
    pub fn delete_one(&self, filter: &Value, options: &PhpArray) -> Result<&Self, Thrown> {
        let filter = self.encode(filter)?;
        check_filter_options(options)?;
        self.command.delete_one(&self.namespace, &filter, options)?;
        Ok(self)
    }

    /// `insertOne($document, $id)`: sets `id` to the document's `_id`,
    /// which may be generated.
    pub fn insert_one(&self, document: &Value, id: Option<&mut Value>) -> Result<&Self, Thrown> {
        let document = self.encode_document(document)?;
        let inserted = self.command.insert_one(&self.namespace, &document)?;
        if let Some(id) = id {
            *id = inserted;
        }
        Ok(self)
    }

    /// `replaceOne($filter, $replacement, $options)`.
    pub fn replace_one(
        &self,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Result<&Self, Thrown> {
        let filter = self.encode(filter)?;
        let mut replacement = self.encode_document(replacement)?;
        // An empty array is a replacement document.
        if matches!(&replacement, Value::Array(array) if array.is_empty()) {
            replacement = StdClass::object(PhpArray::new());
        }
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
        check_filter_options(options)?;
        let check = Check(options);
        check.document("sort")?;
        check.boolean("upsert")?;
        self.command
            .replace_one(&self.namespace, &filter, &replacement, options)?;
        Ok(self)
    }

    /// The encoded and checked arguments of an update.
    fn update(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<(Value, Value), Thrown> {
        let filter = self.encode(filter)?;
        let update = self.encode(update)?;
        if !is_first_key_operator(&update)? && !is_pipeline(&update, false)? {
            return Err(exception::invalid_argument(
                "Expected update operator(s) or non-empty pipeline for $update",
            ));
        }
        Check(options).array("arrayFilters")?;
        check_filter_options(options)?;
        Ok((filter, update))
    }

    /// `updateMany($filter, $update, $options)`.
    pub fn update_many(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<&Self, Thrown> {
        let (filter, update) = self.update(filter, update, options)?;
        Check(options).boolean("upsert")?;
        self.command
            .update_many(&self.namespace, &filter, &update, options)?;
        Ok(self)
    }

    /// `updateOne($filter, $update, $options)`.
    pub fn update_one(
        &self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<&Self, Thrown> {
        let (filter, update) = self.update(filter, update, options)?;
        let check = Check(options);
        check.document("sort")?;
        check.boolean("upsert")?;
        self.command
            .update_one(&self.namespace, &filter, &update, options)?;
        Ok(self)
    }

    /// `withCollection($collection)`: adds writes on another collection of
    /// the same client.
    pub fn with_collection(&self, collection: &Collection) -> Result<Self, Thrown> {
        if !self.manager.is_same(collection.manager()) {
            return Err(exception::invalid_argument(
                "$collection is associated with a different MongoDB\\Driver\\Manager",
            ));
        }
        Ok(Self::new(self.command.clone(), collection))
    }
}

/// The checks of `collation` and `hint`.
fn check_filter_options(options: &PhpArray) -> Result<(), Thrown> {
    let check = Check(options);
    check.document("collation")?;
    check.document_or_string("hint")
}
