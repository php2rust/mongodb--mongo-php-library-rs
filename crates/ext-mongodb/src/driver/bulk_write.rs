//! `MongoDB\Driver\BulkWrite`: inserts, updates and deletes for one
//! collection, run as `insert`, `update` and `delete` commands.
//!
//! Upstream: none

use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use crate::bson::{ObjectId, TypeMap, from_php, from_php_value, to_php_value};
use crate::exception;

/// libmongoc's `MONGOC_ERROR_COMMAND_INVALID_ARG`, the code of the
/// extension's argument errors from libmongoc.
const INVALID_ARG: i64 = 22;

/// One write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Write {
    Insert(bson::Document),
    Update(bson::Document),
    Delete(bson::Document),
}

impl Write {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Insert(_) => "insert",
            Self::Update(_) => "update",
            Self::Delete(_) => "delete",
        }
    }

    /// The write's document in its command.
    pub const fn document(&self) -> &bson::Document {
        match self {
            Self::Insert(document) | Self::Update(document) | Self::Delete(document) => document,
        }
    }

    /// Whether it changes more than one document.
    pub fn is_multi(&self) -> bool {
        match self {
            Self::Insert(_) => false,
            Self::Update(write) => write.get_bool("multi").unwrap_or(false),
            Self::Delete(write) => !matches!(
                write.get("limit"),
                Some(bson::Bson::Int32(1) | bson::Bson::Int64(1))
            ),
        }
    }

    /// The size of the document in a message.
    pub fn size(&self) -> usize {
        bson::serialize_to_vec(self.document()).map_or(0, |bytes| bytes.len())
    }
}

/// `MongoDB\Driver\BulkWrite`: inserts, updates and deletes that
/// `Manager::execute_bulk_write()` sends together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkWrite {
    pub(crate) writes: Vec<Write>,
    pub(crate) ordered: bool,
    pub(crate) bypass_document_validation: Option<bool>,
    pub(crate) comment: Option<Bson>,
    pub(crate) let_: Option<bson::Document>,
}

fn bool_option(options: &PhpArray, name: &str) -> Result<Option<bool>, Thrown> {
    match options.get(&Key::from(name)) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(other) => Err(exception::invalid_argument(format!(
            "Expected \"{name}\" option to be boolean, {} given",
            other.debug_type()
        ))),
    }
}

fn document_option(options: &PhpArray, name: &str) -> Result<Option<bson::Document>, Thrown> {
    match options.get(&Key::from(name)) {
        None | Some(Value::Null) => Ok(None),
        Some(value @ (Value::Array(_) | Value::Object(_))) => from_php(value).map(Some),
        Some(other) => Err(exception::invalid_argument(format!(
            "Expected \"{name}\" option to be array or object, {} given",
            other.debug_type()
        ))),
    }
}

/// A boolean option of `update()` and `delete()`, which the extension
/// converts as PHP's `(bool)` does.
fn truthy_option(options: &PhpArray, name: &str) -> Option<bool> {
    options
        .get(&Key::from(name))
        .filter(|value| !value.is_null())
        .map(Value::is_truthy)
}

/// The first key of a document, if any.
fn first_key(document: &bson::Document) -> Option<&str> {
    document.keys().next().map(String::as_str)
}

/// The BSON document of an update: a list is one with the keys 0, 1, ...
fn update_document(update: &Value) -> Result<bson::Document, Thrown> {
    Ok(match from_php_value(update)? {
        Bson::Document(document) => document,
        Bson::Array(values) => values
            .into_iter()
            .enumerate()
            .map(|(index, value)| (index.to_string(), value))
            .collect(),
        _ => from_php(update)?,
    })
}

/// The array of a document with the keys 0, 1, ... whose values are
/// documents that start with a `$` key: a pipeline. Another document stays
/// as it is.
fn into_pipeline(document: bson::Document) -> Bson {
    let is_stage = |value: &Bson| {
        matches!(value, Bson::Document(stage)
            if first_key(stage).is_some_and(|key| key.starts_with('$')))
    };
    let is_pipeline = !document.is_empty()
        && document
            .iter()
            .enumerate()
            .all(|(index, (key, value))| *key == index.to_string() && is_stage(value));
    if is_pipeline {
        Bson::Array(document.into_iter().map(|(_, value)| value).collect())
    } else {
        Bson::Document(document)
    }
}

impl BulkWrite {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\BulkWrite";

    /// `new BulkWrite($options)`: `ordered` (default `true`),
    /// `bypassDocumentValidation`, `comment` and `let`.
    pub fn new(options: &PhpArray) -> Result<Self, Thrown> {
        Ok(Self {
            writes: Vec::new(),
            ordered: bool_option(options, "ordered")?.unwrap_or(true),
            bypass_document_validation: bool_option(options, "bypassDocumentValidation")?,
            comment: options
                .get(&Key::from("comment"))
                .filter(|value| !value.is_null())
                .map(from_php_value)
                .transpose()?,
            let_: document_option(options, "let")?,
        })
    }

    /// `insert($document)`: the document's `_id`, generated (an
    /// `ObjectId`, put first) when it has none.
    pub fn insert(&mut self, document: &Value) -> Result<Value, Thrown> {
        let mut document = from_php(document)?;
        let id = if let Some(id) = document.get("_id") {
            to_php_value(id, &TypeMap::default())?
        } else {
            let id = ObjectId::generate();
            let mut with_id = bson::doc! { "_id": id.oid() };
            with_id.extend(document);
            document = with_id;
            id.object()
        };
        self.writes.push(Write::Insert(document));
        Ok(id)
    }

    /// `update($filter, $newObj, $updateOptions)`: an update document (only
    /// `$` operators), a pipeline (a list) or a replacement document.
    pub fn update(
        &mut self,
        filter: &Value,
        update: &Value,
        options: &PhpArray,
    ) -> Result<(), Thrown> {
        let filter = from_php(filter)?;
        let multi = truthy_option(options, "multi").unwrap_or(false);
        let upsert = truthy_option(options, "upsert");
        let update_bson = into_pipeline(update_document(update)?);
        if let Bson::Document(document) = &update_bson {
            if first_key(document).is_some_and(|key| key.starts_with('$')) {
                if let Some(key) = document.keys().find(|key| !key.starts_with('$')) {
                    return Err(Thrown::new(
                        exception::INVALID_ARGUMENT_EXCEPTION,
                        format!(
                            "Invalid key '{key}': update only works with $ operators and pipelines"
                        ),
                        INVALID_ARG,
                    ));
                }
            } else {
                if let Some(key) = document.keys().find(|key| key.starts_with('$')) {
                    return Err(Thrown::new(
                        exception::INVALID_ARGUMENT_EXCEPTION,
                        format!("Invalid key '{key}': replace prohibits $ operators"),
                        INVALID_ARG,
                    ));
                }
                if multi {
                    return Err(Thrown::new(
                        exception::INVALID_ARGUMENT_EXCEPTION,
                        "Replacement document conflicts with true \"multi\" option",
                        0,
                    ));
                }
            }
        }
        let mut statement = bson::doc! { "q": filter, "u": update_bson };
        if let Some(upsert) = upsert {
            statement.insert("upsert", upsert);
        }
        if multi {
            statement.insert("multi", true);
        }
        for name in ["collation", "sort"] {
            if let Some(document) = document_option(options, name)? {
                statement.insert(name, document);
            }
        }
        if let Some(filters) = options.get(&Key::from("arrayFilters")) {
            statement.insert("arrayFilters", from_php_value(filters)?);
        }
        if let Some(hint) = options
            .get(&Key::from("hint"))
            .filter(|hint| !hint.is_null())
        {
            statement.insert("hint", from_php_value(hint)?);
        }
        self.writes.push(Write::Update(statement));
        Ok(())
    }

    /// `delete($filter, $deleteOptions)`: `limit` (`true` deletes one).
    pub fn delete(&mut self, filter: &Value, options: &PhpArray) -> Result<(), Thrown> {
        let filter = from_php(filter)?;
        let limit = truthy_option(options, "limit").unwrap_or(false);
        let mut statement = bson::doc! { "q": filter, "limit": i32::from(limit) };
        if let Some(collation) = document_option(options, "collation")? {
            statement.insert("collation", collation);
        }
        if let Some(hint) = options
            .get(&Key::from("hint"))
            .filter(|hint| !hint.is_null())
        {
            statement.insert("hint", from_php_value(hint)?);
        }
        self.writes.push(Write::Delete(statement));
        Ok(())
    }

    /// `count()`: how many writes were added.
    pub const fn count(&self) -> usize {
        self.writes.len()
    }
}
