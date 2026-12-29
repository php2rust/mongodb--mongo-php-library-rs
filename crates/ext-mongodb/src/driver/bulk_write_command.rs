//! `MongoDB\Driver\BulkWriteCommand` and `BulkWriteCommandResult`: writes
//! on several collections with the `bulkWrite` command of MongoDB 8.0.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "a PHP object: each holder adds writes to the same command"
)]

use std::mem;
use std::sync::{Arc, Mutex, MutexGuard};

use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};

use super::{WriteConcernError, WriteError};
use crate::bson::{Document, ObjectId, TypeMap, from_php, from_php_value, to_php, to_php_value};
use crate::exception;

/// libmongoc's code for an invalid argument.
const INVALID_ARG: i64 = 22;
/// The largest number of writes in one command.
const MAX_WRITES: usize = 100_000;
/// The largest document (`maxBsonObjectSize`).
pub const MAX_DOCUMENT: usize = 16_777_216;
/// The largest message (`maxMessageSizeBytes`).
pub const MAX_MESSAGE: usize = 48_000_000;
/// The largest command: servers refuse a body over 16 MiB + 32 KiB.
/// libmongoc fills a message with the writes outside the body (a document
/// sequence), which the Rust driver does not offer for a command. So large
/// writes take more commands here.
pub const MAX_COMMAND: usize = 16_800_000;
/// What the bulk write specification keeps for the other fields.
const MESSAGE_OVERHEAD: usize = 1000;
/// The size of `{ns: ''}`.
const NAMESPACE_OVERHEAD: usize = 14;

fn invalid_command(message: impl Into<String>) -> Thrown {
    Thrown::new(
        exception::INVALID_ARGUMENT_EXCEPTION,
        message.into(),
        INVALID_ARG,
    )
}

/// What a write does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Insert,
    Update,
    Delete,
}

/// A write, and the position of its namespace.
#[derive(Debug, Clone)]
struct Operation {
    kind: Kind,
    namespace: String,
    /// The `_id` of an inserted document.
    id: Option<Bson>,
    /// The fields after `insert`, `update` or `delete`.
    fields: bson::Document,
}

#[derive(Debug, Default)]
struct State {
    operations: Vec<Operation>,
    executed: bool,
}

/// `MongoDB\Driver\BulkWriteCommand`: a clone is the same PHP object.
#[derive(Debug, Clone)]
#[expect(clippy::struct_excessive_bools, reason = "the options are independent")]
pub struct BulkWriteCommand {
    ordered: bool,
    verbose: bool,
    bypass_document_validation: Option<bool>,
    comment: Option<Bson>,
    let_: Option<bson::Document>,
    state: Arc<Mutex<State>>,
}

/// One `bulkWrite` command.
pub struct Batch {
    pub command: bson::Document,
    /// The position of the command's first write.
    pub start: usize,
}

/// The option `name` as a PHP `(bool)`, if the option is there.
fn boolean(options: &PhpArray, name: &str) -> Option<bool> {
    options.get(&Key::from(name)).map(Value::is_truthy)
}

/// The option `name`: an array or an object, if the option is there.
fn document(options: &PhpArray, name: &str) -> Result<Option<bson::Document>, Thrown> {
    match options.get(&Key::from(name)) {
        None => Ok(None),
        Some(value @ (Value::Array(_) | Value::Object(_))) => from_php(value).map(Some),
        Some(other) => Err(exception::invalid_argument(format!(
            "Expected \"{name}\" option to be array or object, {} given",
            other.debug_type()
        ))),
    }
}

/// The `arrayFilters` option.
fn array_filters(options: &PhpArray) -> Result<Option<Bson>, Thrown> {
    const NAME: &str = "arrayFilters";
    if document(options, NAME)?.is_none() {
        return Ok(None);
    }
    let value = options.get(&Key::from(NAME)).cloned().unwrap_or_default();
    match from_php_value(&value)? {
        filters @ Bson::Array(_) => Ok(Some(filters)),
        _ => Err(exception::invalid_argument(format!(
            "Expected \"{NAME}\" option to yield array but got non-sequential keys"
        ))),
    }
}

/// The `hint` option: a name or a document.
fn hint(options: &PhpArray) -> Result<Option<Bson>, Thrown> {
    let Some(value) = options.get(&Key::from("hint")) else {
        return Ok(None);
    };
    if !matches!(value, Value::String(_) | Value::Array(_) | Value::Object(_)) {
        return Err(exception::invalid_argument(format!(
            "Expected \"hint\" option to be string, array, or object, {} given",
            value.debug_type()
        )));
    }
    match from_php_value(value)? {
        hint @ (Bson::String(_) | Bson::Document(_)) => Ok(Some(hint)),
        Bson::Array(_) => Err(exception::invalid_argument(
            "Expected \"hint\" option to yield string or document but got \"array\"",
        )),
        _ => Err(exception::invalid_argument(
            "Expected \"hint\" option to yield string or document",
        )),
    }
}

/// The first key of a document, if it has one.
fn first_key(document: &bson::Document) -> Option<&str> {
    document.keys().next().map(String::as_str)
}

impl BulkWriteCommand {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\BulkWriteCommand";

    /// `new BulkWriteCommand($options)`: `bypassDocumentValidation`,
    /// `comment`, `let`, `ordered` (default `true`) and `verboseResults`.
    pub fn new(options: &PhpArray) -> Result<Self, Thrown> {
        Ok(Self {
            ordered: boolean(options, "ordered").unwrap_or(true),
            verbose: boolean(options, "verboseResults").unwrap_or(false),
            bypass_document_validation: boolean(options, "bypassDocumentValidation"),
            comment: options
                .get(&Key::from("comment"))
                .map(from_php_value)
                .transpose()?,
            let_: document(options, "let")?,
            state: Arc::default(),
        })
    }

    fn state(&self) -> Result<MutexGuard<'_, State>, Thrown> {
        self.state
            .lock()
            .map_err(|_| exception::runtime("The bulk write is unusable after a panic"))
    }

    fn add(&self, operation: Operation) -> Result<(), Thrown> {
        self.state()?.operations.push(operation);
        Ok(())
    }

    /// `count()`.
    pub fn count(&self) -> Result<usize, Thrown> {
        Ok(self.state()?.operations.len())
    }

    /// `insertOne($namespace, $document)`: the document's `_id`, which is
    /// generated (and put last) when it has none.
    pub fn insert_one(&self, namespace: &str, document: &Value) -> Result<Value, Thrown> {
        let mut document = from_php(document)?;
        let id = document
            .entry("_id".to_owned())
            .or_insert_with(|| Bson::ObjectId(ObjectId::generate().oid()))
            .clone();
        self.add(Operation {
            kind: Kind::Insert,
            namespace: namespace.to_owned(),
            id: Some(id.clone()),
            fields: bson::doc! { "document": document },
        })?;
        to_php_value(&id, &TypeMap::default())
    }

    /// An `update`: the options in the order of libmongoc.
    fn add_update(
        &self,
        namespace: &str,
        filter: &Value,
        update: Bson,
        multi: bool,
        options: &PhpArray,
        array_filters: Option<Bson>,
    ) -> Result<(), Thrown> {
        let collation = document(options, "collation")?;
        let hint = hint(options)?;
        let mut fields = bson::doc! {
            "filter": from_php(filter)?,
            "updateMods": update,
            "multi": multi,
        };
        let sort = if multi {
            None
        } else {
            document(options, "sort")?
        };
        let optional = [
            ("upsert", boolean(options, "upsert").map(Bson::Boolean)),
            ("arrayFilters", array_filters),
            ("collation", collation.map(Bson::Document)),
            ("hint", hint),
            ("sort", sort.map(Bson::Document)),
        ];
        for (name, value) in optional {
            if let Some(value) = value {
                fields.insert(name, value);
            }
        }
        self.add(Operation {
            kind: Kind::Update,
            namespace: namespace.to_owned(),
            id: None,
            fields,
        })
    }

    fn update(
        &self,
        namespace: &str,
        filter: &Value,
        update: &Value,
        multi: bool,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let update = from_php_update(update)?;
        if let Bson::Document(document) = &update
            && let Some(key) = first_key(document).filter(|key| !key.starts_with('$'))
        {
            return Err(invalid_command(format!(
                "Invalid key '{key}': update only works with $ operators and pipelines"
            )));
        }
        let filters = array_filters(options)?;
        self.add_update(namespace, filter, update, multi, options, filters)
    }

    /// `updateOne($namespace, $filter, $update, $options)`:
    /// `arrayFilters`, `collation`, `hint`, `sort` and `upsert`.
    pub fn update_one(
        &self,
        namespace: &str,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        self.update(namespace, filter, update, false, options)
    }

    /// `updateMany($namespace, $filter, $update, $options)`:
    /// `arrayFilters`, `collation`, `hint` and `upsert`.
    pub fn update_many(
        &self,
        namespace: &str,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        self.update(namespace, filter, update, true, options)
    }

    /// `replaceOne($namespace, $filter, $replacement, $options)`:
    /// `collation`, `hint`, `sort` and `upsert`.
    pub fn replace_one(
        &self,
        namespace: &str,
        filter: &Value,
        replacement: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let replacement = from_php(replacement)?;
        if let Some(key) = first_key(&replacement).filter(|key| key.starts_with('$')) {
            return Err(invalid_command(format!(
                "Invalid key '{key}': replace prohibits $ operators"
            )));
        }
        self.add_update(
            namespace,
            filter,
            Bson::Document(replacement),
            false,
            options,
            None,
        )
    }

    fn delete(
        &self,
        namespace: &str,
        filter: &Value,
        multi: bool,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let mut fields = bson::doc! { "filter": from_php(filter)?, "multi": multi };
        if let Some(collation) = document(options, "collation")? {
            fields.insert("collation", collation);
        }
        if let Some(hint) = hint(options)? {
            fields.insert("hint", hint);
        }
        self.add(Operation {
            kind: Kind::Delete,
            namespace: namespace.to_owned(),
            id: None,
            fields,
        })
    }

    /// `deleteOne($namespace, $filter, $options)`: `collation` and `hint`.
    pub fn delete_one(
        &self,
        namespace: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        self.delete(namespace, filter, false, options)
    }

    /// `deleteMany($namespace, $filter, $options)`: `collation` and
    /// `hint`.
    pub fn delete_many(
        &self,
        namespace: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        self.delete(namespace, filter, true, options)
    }

    /// The commands of the writes. A bulk write runs one time only.
    ///
    /// The commands before a write that is too large still run, so its
    /// exception is the last item.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "the batches borrow the operations"
    )]
    pub(super) fn start(&self, acknowledged: bool) -> Result<Vec<Result<Batch, Thrown>>, Thrown> {
        let mut state = self.state()?;
        if state.executed {
            return Err(invalid_command("bulk write already executed"));
        }
        if state.operations.is_empty() {
            return Err(invalid_command("cannot do `bulkWrite` with no models"));
        }
        if !acknowledged {
            for (set, name) in [
                (self.verbose, "verbose results"),
                (self.ordered, "ordered writes"),
            ] {
                if set {
                    return Err(invalid_command(format!(
                        "Cannot request unacknowledged write concern and {name}."
                    )));
                }
            }
            check_inserts(&state.operations)?;
        }
        state.executed = true;
        let mut batches = Vec::new();
        let mut start = 0;
        while start < state.operations.len() {
            let (operations, namespaces) = match batch(&state.operations, start) {
                Ok(batch) => batch,
                Err(thrown) => {
                    batches.push(Err(thrown));
                    break;
                }
            };
            let end = start + operations.len();
            batches.push(Ok(Batch {
                command: self.command(operations, namespaces),
                start,
            }));
            start = end;
        }
        Ok(batches)
    }

    fn command(&self, operations: Vec<Bson>, namespaces: Vec<&str>) -> bson::Document {
        let mut command = bson::doc! {
            "bulkWrite": 1,
            "errorsOnly": !self.verbose,
            "ordered": self.ordered,
        };
        if let Some(comment) = &self.comment {
            command.insert("comment", comment.clone());
        }
        if let Some(bypass) = self.bypass_document_validation {
            command.insert("bypassDocumentValidation", bypass);
        }
        if let Some(variables) = &self.let_ {
            command.insert("let", variables.clone());
        }
        let namespaces: Vec<Bson> = namespaces
            .into_iter()
            .map(|namespace| Bson::Document(bson::doc! { "ns": namespace }))
            .collect();
        command.insert("nsInfo", namespaces);
        command.insert("ops", operations);
        command
    }
}

/// An update document, or the stages of a pipeline.
fn from_php_update(update: &Value) -> Result<Bson, Thrown> {
    match update {
        Value::Array(array) if array.is_empty() => Ok(Bson::Document(bson::Document::new())),
        _ => match from_php_value(update)? {
            update @ (Bson::Document(_) | Bson::Array(_)) => Ok(update),
            _ => from_php(update).map(Bson::Document),
        },
    }
}

/// Refuses an unacknowledged bulk write with an insert or a replacement
/// that the server would refuse without an answer.
fn check_inserts(operations: &[Operation]) -> Result<(), Thrown> {
    let mut largest = 0;
    for operation in operations {
        let document = match operation.kind {
            Kind::Insert => operation.fields.get_document("document").ok(),
            Kind::Update => operation
                .fields
                .get_document("updateMods")
                .ok()
                .filter(|update| first_key(update).is_none_or(|key| !key.starts_with('$'))),
            Kind::Delete => None,
        };
        if let Some(document) = document {
            largest = largest.max(serialized_size(document)?);
        }
    }
    if largest > MAX_DOCUMENT {
        return Err(invalid_command(format!(
            "Unacknowledged `bulkWrite` includes insert of size: {largest}, exceeding maxBsonObjectSize: {MAX_DOCUMENT}"
        )));
    }
    Ok(())
}

fn serialized_size(document: &bson::Document) -> Result<usize, Thrown> {
    bson::serialize_to_vec(document)
        .map(|bytes| bytes.len())
        .map_err(|error| exception::unexpected_value(error.to_string()))
}

/// What an element of an array takes besides its document: the type and
/// the index as a string. libmongoc sends the writes without them.
pub fn element_overhead(index: usize) -> usize {
    2 + index
        .checked_ilog10()
        .map_or(1, |digits| digits as usize + 1)
}

/// The writes from `start` that fit in one command, and their namespaces.
fn batch(operations: &[Operation], start: usize) -> Result<(Vec<Bson>, Vec<&str>), Thrown> {
    let mut namespaces: Vec<&str> = Vec::new();
    let mut documents = Vec::new();
    let mut bytes = MESSAGE_OVERHEAD;
    for operation in operations.iter().skip(start).take(MAX_WRITES) {
        let known = namespaces
            .iter()
            .position(|namespace| *namespace == operation.namespace);
        let namespace = known.unwrap_or(namespaces.len());
        let name = match operation.kind {
            Kind::Insert => "insert",
            Kind::Update => "update",
            Kind::Delete => "delete",
        };
        let mut document = bson::doc! { name: i32::try_from(namespace).unwrap_or(i32::MAX) };
        document.extend(operation.fields.clone());
        let mut size = serialized_size(&document)? + element_overhead(documents.len());
        if known.is_none() {
            size +=
                NAMESPACE_OVERHEAD + operation.namespace.len() + element_overhead(namespaces.len());
        }
        if bytes + size > MAX_MESSAGE && documents.is_empty() {
            // libmongoc counts in the command, not in the bulk write.
            return Err(invalid_command(format!(
                "unable to send document at index 0. Sending would exceed maxMessageSizeBytes={MAX_MESSAGE}"
            )));
        }
        if bytes + size > MAX_COMMAND && !documents.is_empty() {
            break;
        }
        bytes += size;
        if known.is_none() {
            namespaces.push(&operation.namespace);
        }
        documents.push(Bson::Document(document));
    }
    Ok((documents, namespaces))
}

impl PhpObject for BulkWriteCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let mut properties = PhpArray::from_iter([(
            "bypassDocumentValidation",
            self.bypass_document_validation
                .map_or(Value::Null, Value::Bool),
        )]);
        if let Some(comment) = &self.comment {
            properties.insert(
                "comment",
                to_php_value(comment, &TypeMap::default()).unwrap_or_default(),
            );
        }
        if let Some(variables) = &self.let_ {
            properties.insert(
                "let",
                to_php(variables, &TypeMap::default()).unwrap_or_default(),
            );
        }
        properties.insert("ordered", Value::Bool(self.ordered));
        properties.insert("verboseResults", Value::Bool(self.verbose));
        properties.insert("session", Value::Null);
        properties
    }

    fn instance_of(&self, class: &str) -> bool {
        class
            .trim_start_matches('\\')
            .eq_ignore_ascii_case("Countable")
    }
}

/// `MongoDB\Driver\BulkWriteCommandResult`.
#[derive(Debug, Clone, Default)]
pub struct BulkWriteCommandResult {
    acknowledged: bool,
    inserted: i64,
    matched: i64,
    modified: i64,
    upserted: i64,
    deleted: i64,
    inserts: Option<Document>,
    updates: Option<Document>,
    deletes: Option<Document>,
}

impl BulkWriteCommandResult {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\BulkWriteCommandResult";

    fn acknowledged<T>(&self, method: &str, value: T) -> Result<T, Thrown> {
        if self.acknowledged {
            Ok(value)
        } else {
            Err(exception::logic(format!(
                "{}::{method}() should not be called for an unacknowledged write result",
                Self::CLASS
            )))
        }
    }

    /// `isAcknowledged()`.
    pub const fn is_acknowledged(&self) -> bool {
        self.acknowledged
    }

    /// `getInsertedCount()`.
    pub fn inserted_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getInsertedCount", self.inserted)
    }

    /// `getMatchedCount()`.
    pub fn matched_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getMatchedCount", self.matched)
    }

    /// `getModifiedCount()`.
    pub fn modified_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getModifiedCount", self.modified)
    }

    /// `getUpsertedCount()`.
    pub fn upserted_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getUpsertedCount", self.upserted)
    }

    /// `getDeletedCount()`.
    pub fn deleted_count(&self) -> Result<i64, Thrown> {
        self.acknowledged("getDeletedCount", self.deleted)
    }

    /// `getInsertResults()`: with `verboseResults`, a document of the
    /// writes' positions.
    pub fn insert_results(&self) -> Result<Option<&Document>, Thrown> {
        self.acknowledged("getInsertResults", self.inserts.as_ref())
    }

    /// `getUpdateResults()`.
    pub fn update_results(&self) -> Result<Option<&Document>, Thrown> {
        self.acknowledged("getUpdateResults", self.updates.as_ref())
    }

    /// `getDeleteResults()`.
    pub fn delete_results(&self) -> Result<Option<&Document>, Thrown> {
        self.acknowledged("getDeleteResults", self.deletes.as_ref())
    }
}

/// A results document as a PHP value.
fn results(document: Option<&Document>) -> Value {
    document.cloned().map_or(Value::Null, Document::object)
}

impl PhpObject for BulkWriteCommandResult {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("isAcknowledged", Value::Bool(self.acknowledged)),
            ("insertedCount", Value::Int(self.inserted)),
            ("matchedCount", Value::Int(self.matched)),
            ("modifiedCount", Value::Int(self.modified)),
            ("upsertedCount", Value::Int(self.upserted)),
            ("deletedCount", Value::Int(self.deleted)),
            ("insertResults", results(self.inserts.as_ref())),
            ("updateResults", results(self.updates.as_ref())),
            ("deleteResults", results(self.deletes.as_ref())),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(match name.to_ascii_lowercase().as_str() {
            "isacknowledged" => Ok(Value::Bool(self.acknowledged)),
            "getinsertedcount" => self.inserted_count().map(Value::Int),
            "getmatchedcount" => self.matched_count().map(Value::Int),
            "getmodifiedcount" => self.modified_count().map(Value::Int),
            "getupsertedcount" => self.upserted_count().map(Value::Int),
            "getdeletedcount" => self.deleted_count().map(Value::Int),
            "getinsertresults" => self.insert_results().map(results),
            "getupdateresults" => self.update_results().map(results),
            "getdeleteresults" => self.delete_results().map(results),
            _ => return None,
        })
    }
}

/// What the commands of a bulk write did.
#[expect(clippy::struct_excessive_bools, reason = "the options are independent")]
pub(super) struct Outcome {
    ordered: bool,
    verbose: bool,
    /// The kind of each write, and the `_id` of an inserted document.
    writes: Vec<(Kind, Option<Bson>)>,
    result: BulkWriteCommandResult,
    inserts: bson::Document,
    updates: bson::Document,
    deletes: bson::Document,
    write_errors: PhpArray,
    first_error: Option<i64>,
    write_concern_errors: Vec<Value>,
    /// The number of commands that the server answered.
    replies: usize,
}

/// An integer of a document.
fn int(document: &bson::Document, key: &str) -> i64 {
    match document.get(key) {
        Some(Bson::Int32(n)) => i64::from(*n),
        Some(Bson::Int64(n)) => *n,
        #[expect(clippy::cast_possible_truncation, reason = "a count")]
        Some(Bson::Double(n)) => *n as i64,
        _ => 0,
    }
}

impl Outcome {
    pub(super) fn new(bulk: &BulkWriteCommand, acknowledged: bool) -> Result<Self, Thrown> {
        Ok(Self {
            ordered: bulk.ordered,
            verbose: bulk.verbose,
            writes: bulk
                .state()?
                .operations
                .iter()
                .map(|operation| (operation.kind, operation.id.clone()))
                .collect(),
            result: BulkWriteCommandResult {
                acknowledged,
                ..BulkWriteCommandResult::default()
            },
            inserts: bson::Document::new(),
            updates: bson::Document::new(),
            deletes: bson::Document::new(),
            write_errors: PhpArray::new(),
            first_error: None,
            write_concern_errors: Vec::new(),
            replies: 0,
        })
    }

    /// Adds the counts of a reply, and its write concern error.
    pub(super) fn add_reply(&mut self, reply: &bson::Document) -> Result<(), Thrown> {
        self.replies += 1;
        self.result.inserted += int(reply, "nInserted");
        self.result.matched += int(reply, "nMatched");
        self.result.modified += int(reply, "nModified");
        self.result.upserted += int(reply, "nUpserted");
        self.result.deleted += int(reply, "nDeleted");
        if let Ok(error) = reply.get_document("writeConcernError") {
            self.write_concern_errors
                .push(Value::new_object(WriteConcernError {
                    code: int(error, "code"),
                    message: error.get_str("errmsg").unwrap_or_default().to_owned(),
                    info: Some(error_info(error)?),
                }));
        }
        Ok(())
    }

    /// Adds the result of one write; `start` is the position of the
    /// command's first write.
    pub(super) fn add_result(&mut self, start: usize, result: &Value) -> Result<(), Thrown> {
        let result = from_php(result)?;
        let index = i64::try_from(start).unwrap_or(i64::MAX) + int(&result, "idx");
        if int(&result, "ok") == 0 {
            self.first_error.get_or_insert(index);
            self.write_errors.insert(
                index,
                Value::new_object(WriteError {
                    code: int(&result, "code"),
                    index,
                    message: result.get_str("errmsg").unwrap_or_default().to_owned(),
                    info: Some(error_info(&result)?),
                }),
            );
            return Ok(());
        }
        let Some((kind, id)) = usize::try_from(index)
            .ok()
            .and_then(|index| self.writes.get(index))
        else {
            return Ok(());
        };
        let key = index.to_string();
        match kind {
            Kind::Insert => {
                let id = id.clone().unwrap_or(Bson::Null);
                self.inserts.insert(key, bson::doc! { "insertedId": id });
            }
            Kind::Update => {
                let mut update = bson::doc! {
                    "matchedCount": int(&result, "n"),
                    "modifiedCount": int(&result, "nModified"),
                };
                if let Some(id) = result
                    .get_document("upserted")
                    .ok()
                    .and_then(|upserted| upserted.get("_id"))
                {
                    update.insert("upsertedId", id.clone());
                }
                self.updates.insert(key, update);
            }
            Kind::Delete => {
                self.deletes
                    .insert(key, bson::doc! { "deletedCount": int(&result, "n") });
            }
        }
        Ok(())
    }

    /// Whether an error ends an ordered bulk write.
    pub(super) const fn must_stop(&self) -> bool {
        self.ordered && self.first_error.is_some()
    }

    /// The result, with the documents of a verbose bulk write.
    fn result(&mut self) -> BulkWriteCommandResult {
        let mut result = mem::take(&mut self.result);
        if self.verbose {
            result.inserts = Some(Document::from_document(mem::take(&mut self.inserts)));
            result.updates = Some(Document::from_document(mem::take(&mut self.updates)));
            result.deletes = Some(Document::from_document(mem::take(&mut self.deletes)));
        }
        result
    }

    /// Whether a write succeeded.
    fn has_partial_result(&self) -> bool {
        self.replies > 0
            && self.first_error.is_none_or(|first| {
                if self.ordered {
                    first > 0
                } else {
                    self.write_errors.len() < self.writes.len()
                }
            })
    }

    /// Adds the properties of the exception.
    fn exception(mut self, thrown: Thrown, error_reply: Value) -> Thrown {
        let partial = if self.has_partial_result() {
            Value::new_object(self.result())
        } else {
            Value::Null
        };
        thrown
            .with_property("errorReply", error_reply)
            .with_property("partialResult", partial)
            .with_property("writeErrors", Value::Array(self.write_errors))
            .with_property(
                "writeConcernErrors",
                Value::Array(PhpArray::list(self.write_concern_errors)),
            )
    }

    /// The exception for a command that failed as a whole.
    pub(super) fn failed(self, thrown: Thrown) -> Thrown {
        if !exception::is_a(&thrown.class, exception::SERVER_EXCEPTION) {
            let is_argument = exception::is_a(&thrown.class, exception::INVALID_ARGUMENT_EXCEPTION);
            if is_argument && self.replies == 0 {
                return thrown;
            }
            let labels = thrown.property("errorLabels").cloned();
            let message = format!(
                "Bulk write failed due to previous {}: {}",
                thrown.class,
                thrown.message.to_string_lossy()
            );
            let mut failed = Thrown::new(exception::BULK_WRITE_COMMAND_EXCEPTION, message, 0);
            if let Some(labels) = labels {
                failed = failed.with_property("errorLabels", labels);
            }
            return self.exception(failed.append_previous(thrown), Value::Null);
        }
        let reply = thrown
            .property("resultDocument")
            .and_then(|reply| Document::from_php(reply).ok())
            .map_or(Value::Null, Document::object);
        let labels = thrown.property("errorLabels").cloned();
        let mut failed = Thrown::new(
            exception::BULK_WRITE_COMMAND_EXCEPTION,
            thrown.message.clone(),
            thrown.code,
        );
        if let Some(labels) = labels {
            failed = failed.with_property("errorLabels", labels);
        }
        self.exception(failed, reply)
    }

    /// The result, or the exception for the errors.
    pub(super) fn finish(mut self) -> Result<BulkWriteCommandResult, Thrown> {
        if self.write_errors.is_empty() && self.write_concern_errors.is_empty() {
            return Ok(self.result());
        }
        let thrown = Thrown::new(
            exception::BULK_WRITE_COMMAND_EXCEPTION,
            "Bulk write failed",
            0,
        );
        Err(self.exception(thrown, Value::Null))
    }
}

/// The `errInfo` of an error: an empty document when there is none.
fn error_info(error: &bson::Document) -> Result<Value, Thrown> {
    error.get_document("errInfo").map_or_else(
        |_| Ok(StdClass::object(PhpArray::new())),
        |info| to_php(info, &TypeMap::default()),
    )
}
