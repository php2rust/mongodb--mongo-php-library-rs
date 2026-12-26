//! `MongoDB\Operation\BulkWrite`: several kinds of writes on a
//! collection.
//!
//! Upstream: mongodb/mongodb src/Operation/BulkWrite.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use php2rs_ext_mongodb::driver::{BulkWrite as Bulk, Manager};

use super::{
    Check, check_write_concern_in_transaction, codec, pick, to_object, unset_default_write_concern,
    unset_if_false, with_defaults, write_execute_options,
};
use crate::codec::DocumentCodecObject;
use crate::functions::{
    builder_encode, create_namespace, is_document, is_first_key_operator, is_pipeline, option,
};
use crate::{BulkWriteResult, exception};

/// A checked operation.
#[derive(Debug, Clone)]
enum Write {
    Insert(Value),
    Delete(Value, PhpArray),
    Update(Value, Value, PhpArray),
}

/// `MongoDB\Operation\BulkWrite`.
#[derive(Debug, Clone)]
pub struct BulkWrite {
    namespace: String,
    operations: Vec<Write>,
    options: PhpArray,
}

/// The arguments of one operation, with the names of its errors.
struct Arguments<'a> {
    index: usize,
    kind: &'a str,
    arguments: &'a PhpArray,
}

impl Arguments<'_> {
    /// `$operations[%d]["%s"]`.
    fn name(&self) -> String {
        format!("$operations[{}][\"{}\"]", self.index, self.kind)
    }

    fn get(&self, position: i64) -> Option<&Value> {
        self.arguments.get(&Key::Int(position))
    }

    fn required(&self, position: i64, ordinal: &str) -> Result<&Value, Thrown> {
        self.get(position).ok_or_else(|| {
            exception::invalid_argument(format!("Missing {ordinal} argument for {}", self.name()))
        })
    }

    /// The options at `position`: an array, or an empty one for `null`.
    fn options(&self, position: i64) -> Result<PhpArray, Thrown> {
        match self.get(position) {
            None | Some(Value::Null) => Ok(PhpArray::new()),
            Some(Value::Array(options)) => Ok(options.clone()),
            Some(other) => Err(exception::invalid_type(
                &format!("{}[{position}]", self.name()),
                other,
                &["array"],
            )),
        }
    }

    /// `isset($args[$position][$option]) && ! is_document(...)`.
    fn check_document(&self, position: i64, options: &PhpArray, name: &str) -> Result<(), Thrown> {
        match option(options, name) {
            Some(value) if !is_document(value) => Err(exception::expected_document_type(
                &format!("{}[{position}][\"{name}\"]", self.name()),
                value,
            )),
            _ => Ok(()),
        }
    }

    fn check_upsert(&self, options: &PhpArray) -> Result<(), Thrown> {
        match options.get(&Key::from("upsert")) {
            Some(Value::Bool(_)) | None => Ok(()),
            Some(other) => Err(exception::invalid_type(
                &format!("{}[2][\"upsert\"]", self.name()),
                other,
                &["boolean"],
            )),
        }
    }

    fn filter(&self, first: &Value, encoder: Option<&Value>) -> Result<Value, Thrown> {
        builder_encode(encoder, first)
    }

    /// `deleteMany` and `deleteOne`.
    fn delete(&self, first: &Value, encoder: Option<&Value>) -> Result<Write, Thrown> {
        let filter = self.filter(first, encoder)?;
        let mut options = self.options(1)?;
        options.insert(
            "limit",
            Value::Int(i64::from(self.kind == BulkWrite::DELETE_ONE)),
        );
        self.check_document(1, &options, "collation")?;
        Ok(Write::Delete(filter, options))
    }

    /// `replaceOne`.
    fn replace(
        &self,
        first: &Value,
        codec: Option<&DocumentCodecObject>,
        encoder: Option<&Value>,
    ) -> Result<Write, Thrown> {
        let filter = self.filter(first, encoder)?;
        let second = self.required(1, "second")?;
        let encoded = codec.map(|codec| codec.encode(second)).transpose()?;
        let name = self.name();
        // Upstream checks the document from before the codec.
        if !is_document(second) {
            return Err(exception::expected_document_type(
                &format!("{name}[1]"),
                second,
            ));
        }
        let checked = match second {
            Value::Array(array) if array.is_empty() => to_object(second),
            other => other.clone(),
        };
        if is_first_key_operator(&checked)? {
            return Err(exception::invalid_argument(format!(
                "First key in {name}[1] is an update operator"
            )));
        }
        if is_pipeline(&checked, true)? {
            return Err(exception::invalid_argument(format!(
                "{name}[1] is an update pipeline"
            )));
        }
        let mut options = self.options(2)?;
        options.insert("multi", Value::Bool(false));
        let options = with_defaults(&options, &[("upsert", Value::Bool(false))]);
        self.check_document(2, &options, "collation")?;
        self.check_document(2, &options, "sort")?;
        self.check_upsert(&options)?;
        Ok(Write::Update(
            filter,
            encoded.unwrap_or_else(|| second.clone()),
            options,
        ))
    }

    /// `updateMany` and `updateOne`.
    fn update(&self, first: &Value, encoder: Option<&Value>) -> Result<Write, Thrown> {
        let filter = self.filter(first, encoder)?;
        let name = self.name();
        let update = builder_encode(encoder, self.required(1, "second")?)?;
        let is_update = is_document(&update) && is_first_key_operator(&update)?;
        if !is_update {
            if !matches!(update, Value::Array(_) | Value::Object(_)) {
                return Err(Thrown::new(
                    "TypeError",
                    format!(
                        "MongoDB\\is_pipeline(): Argument #1 ($pipeline) must be of type object|array, {} given",
                        update.debug_type()
                    ),
                    0,
                ));
            }
            if !is_pipeline(&update, false)? {
                return Err(exception::invalid_argument(format!(
                    "Expected update operator(s) or non-empty pipeline for {name}[1]"
                )));
            }
        }
        let multi = self.kind == BulkWrite::UPDATE_MANY;
        let mut options = self.options(2)?;
        options.insert("multi", Value::Bool(multi));
        let options = with_defaults(&options, &[("upsert", Value::Bool(false))]);
        if let Some(filters) = option(&options, "arrayFilters")
            && !matches!(filters, Value::Array(_))
        {
            return Err(exception::invalid_type(
                &format!("{name}[2][\"arrayFilters\"]"),
                filters,
                &["array"],
            ));
        }
        self.check_document(2, &options, "collation")?;
        self.check_document(2, &options, "sort")?;
        if multi && option(&options, "sort").is_some() {
            return Err(exception::invalid_argument(format!(
                "\"sort\" option cannot be used with {name}"
            )));
        }
        self.check_upsert(&options)?;
        Ok(Write::Update(filter, update, options))
    }
}

/// One operation of `validateOperations()`.
fn validate(
    index: usize,
    operation: &Value,
    codec: Option<&DocumentCodecObject>,
    encoder: Option<&Value>,
) -> Result<Write, Thrown> {
    let Value::Array(operation) = operation else {
        return Err(exception::invalid_type(
            &format!("$operations[{index}]"),
            operation,
            &["array"],
        ));
    };
    let mut pairs = operation.iter();
    let (Some((kind, arguments)), None) = (pairs.next(), pairs.next()) else {
        return Err(exception::invalid_argument(format!(
            "Expected one element in $operation[{index}], actually: {}",
            operation.len()
        )));
    };
    let kind = ops::to_string(&kind.to_value())?
        .to_string_lossy()
        .into_owned();
    let empty = PhpArray::new();
    let call = Arguments {
        index,
        kind: &kind,
        arguments: match arguments {
            Value::Array(arguments) => arguments,
            _ => &empty,
        },
    };
    let first = call.required(0, "first")?;
    if !is_document(first) {
        return Err(exception::expected_document_type(
            &format!("{}[0]", call.name()),
            first,
        ));
    }
    match kind.as_str() {
        BulkWrite::INSERT_ONE => codec
            .map_or_else(|| Ok(first.clone()), |codec| codec.encode(first))
            .map(Write::Insert),
        BulkWrite::DELETE_MANY | BulkWrite::DELETE_ONE => call.delete(first, encoder),
        BulkWrite::REPLACE_ONE => call.replace(first, codec, encoder),
        BulkWrite::UPDATE_MANY | BulkWrite::UPDATE_ONE => call.update(first, encoder),
        _ => Err(exception::invalid_argument(format!(
            "Unknown operation type \"{kind}\" in $operations[{index}]"
        ))),
    }
}

impl BulkWrite {
    /// `BulkWrite::DELETE_MANY`.
    pub const DELETE_MANY: &'static str = "deleteMany";
    /// `BulkWrite::DELETE_ONE`.
    pub const DELETE_ONE: &'static str = "deleteOne";
    /// `BulkWrite::INSERT_ONE`.
    pub const INSERT_ONE: &'static str = "insertOne";
    /// `BulkWrite::REPLACE_ONE`.
    pub const REPLACE_ONE: &'static str = "replaceOne";
    /// `BulkWrite::UPDATE_MANY`.
    pub const UPDATE_MANY: &'static str = "updateMany";
    /// `BulkWrite::UPDATE_ONE`.
    pub const UPDATE_ONE: &'static str = "updateOne";

    /// `new BulkWrite($databaseName, $collectionName, $operations,
    /// $options)`: `operations` is a list of `[$type => $arguments]`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        operations: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let namespace = create_namespace(database_name, collection_name)?;
        if operations.is_empty() {
            return Err(exception::invalid_argument("$operations is empty"));
        }
        if !operations.is_list() {
            return Err(exception::invalid_argument("$operations is not a list"));
        }
        let mut options = with_defaults(options, &[("ordered", Value::Bool(true))]);
        let check = Check(&options);
        check.builder_encoder()?;
        check.boolean("bypassDocumentValidation")?;
        check.codec()?;
        if let Some(ordered) = options.get(&Key::from("ordered"))
            && !matches!(ordered, Value::Bool(_))
        {
            return Err(exception::invalid_type(
                "\"ordered\" option",
                ordered,
                &["boolean"],
            ));
        }
        check.session()?;
        check.write_concern()?;
        check.document("let")?;
        unset_if_false(&mut options, "bypassDocumentValidation");
        unset_default_write_concern(&mut options);
        let operations = operations
            .values()
            .enumerate()
            .map(|(index, operation)| {
                validate(
                    index,
                    operation,
                    codec(&options),
                    option(&options, "builderEncoder"),
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            namespace,
            operations,
            options,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<BulkWriteResult, Thrown> {
        check_write_concern_in_transaction(&self.options)?;
        let mut options = pick(
            &self.options,
            &["ordered", "bypassDocumentValidation", "comment"],
        );
        if let Some(variables) = option(&self.options, "let") {
            options.insert("let", to_object(variables));
        }
        let mut bulk = Bulk::new(&options)?;
        let mut inserted_ids = PhpArray::new();
        for (index, operation) in self.operations.iter().enumerate() {
            match operation {
                Write::Insert(document) => {
                    let id = bulk.insert(document)?;
                    inserted_ids.insert(i64::try_from(index).unwrap_or(i64::MAX), id);
                }
                Write::Delete(filter, options) => bulk.delete(filter, options)?,
                Write::Update(filter, update, options) => bulk.update(filter, update, options)?,
            }
        }
        let write_result = manager.execute_bulk_write(
            &self.namespace,
            &bulk,
            &write_execute_options(&self.options),
        )?;
        Ok(BulkWriteResult::new(write_result, inserted_ids))
    }
}
