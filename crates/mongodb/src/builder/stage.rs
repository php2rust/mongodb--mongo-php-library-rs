//! `MongoDB\Builder\Stage`: the factory of the pipeline stages.
//!
//! Upstream: mongodb/mongodb src/Builder/Stage.php

use php2rs_compatibility_tools::value::object::{is_instance, to_array};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, error_handler, ops};
use php2rs_ext_mongodb::bson::SERIALIZABLE;

use super::Pipeline;
use super::operator::Argument;
pub use super::operators::stage::*;
use super::types::{accept, is_undefined, type_error};
use crate::exception;

const MATCH_TYPES: &str = "DateTimeInterface|QueryInterface|FieldQueryInterface|Type|stdClass|array|string|int|float|bool|null";

/// `match(...$queries)`: filters the documents with a query, from query
/// operators and fields.
///
/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/match/>
pub fn r#match(queries: impl Into<PhpArray>) -> Result<Value, Thrown> {
    let queries = queries.into();
    for (index, value) in queries.values().enumerate() {
        accept(MATCH_TYPES, value.clone()).map_err(|value| {
            type_error(
                "MongoDB\\Builder\\Stage::match",
                index + 1,
                None,
                MATCH_TYPES,
                &value,
            )
        })?;
    }
    generated_match(queries)
}

/// `out($coll, $db, $timeseries)`: writes the documents to a collection.
/// This must be the last stage. A `$coll` that is not a string (a document
/// with `db` and `coll`) is deprecated.
///
/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/out/>
pub fn out(
    coll: impl Argument,
    db: impl Argument,
    timeseries: impl Argument,
) -> Result<Value, Thrown> {
    let arguments = [
        (
            "coll",
            "Document|Serializable|stdClass|array|string",
            coll.into(),
        ),
        ("db", "Optional|string", db.into()),
        (
            "timeseries",
            "Optional|Document|Serializable|stdClass|array",
            timeseries.into(),
        ),
    ];
    for (index, (name, types, value)) in arguments.iter().enumerate() {
        accept(types, value.clone()).map_err(|value| {
            type_error(
                "MongoDB\\Builder\\Stage::out",
                index + 1,
                Some(name),
                types,
                &value,
            )
        })?;
    }
    let [(.., mut coll), (.., mut db), (.., timeseries)] = arguments;
    if !matches!(coll, Value::String(_)) {
        error_handler::user_deprecated(format!(
            "Since mongodb/mongodb 2.4: MongoDB\\Builder\\Stage::out() first argument must be the collection name. Passing \"{}\" is deprecated",
            coll.debug_type()
        ))?;
        if !is_undefined(&db) || !is_undefined(&timeseries) {
            return Err(exception::invalid_argument(
                "When passing a non-string first argument, the $db and $timeseries arguments must not be passed.",
            ));
        }
        let fields = document_fields(&coll)?;
        let Some(name @ Value::String(_)) = fields.as_ref().and_then(|f| f.get(&Key::from("coll")))
        else {
            return Err(exception::invalid_argument(
                "When passing a non-string first argument, it must be an array or object with a \"coll\" string field.",
            ));
        };
        coll = name.clone();
        if let Some(name) = fields
            .as_ref()
            .and_then(|fields| fields.get(&Key::from("db")))
            .filter(|name| !name.is_null())
        {
            db = ops::to_string(name).map_or(Value::Null, Value::String);
        }
    }
    generated_out(coll, db, timeseries)
}

/// The array of a document given as `$coll`; `None` for a BSON document,
/// which PHP refuses.
fn document_fields(coll: &Value) -> Result<Option<PhpArray>, Thrown> {
    Ok(match coll {
        Value::Array(fields) => Some(fields.clone()),
        Value::Object(object) if is_instance(&**object, SERIALIZABLE) => object
            .call_method("bsonSerialize", &[])
            .transpose()?
            .map(|document| to_array(&document)),
        Value::Object(object) if is_instance(&**object, "stdClass") => Some(object.properties()),
        _ => None,
    })
}

/// A class with `MongoDB\Builder\Stage\FluentFactoryTrait`: collects
/// stages with one method call for each.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FluentPipelineFactory {
    pipeline: Vec<Value>,
}

impl FluentPipelineFactory {
    /// A factory without stages.
    pub fn new() -> Self {
        Self::default()
    }

    /// `getPipeline()`.
    pub fn pipeline(&self) -> Result<Value, Thrown> {
        Pipeline::new(&PhpArray::list(self.pipeline.iter().cloned()))
    }

    /// `$this->pipeline[] = $stage`.
    #[must_use]
    pub fn stage(mut self, stage: Value) -> Self {
        self.pipeline.push(stage);
        self
    }

    /// [`match`](r#match).
    pub fn r#match(self, queries: impl Into<PhpArray>) -> Result<Self, Thrown> {
        Ok(self.stage(r#match(queries)?))
    }

    /// [`out`].
    pub fn out(
        self,
        coll: impl Argument,
        db: impl Argument,
        timeseries: impl Argument,
    ) -> Result<Self, Thrown> {
        Ok(self.stage(out(coll, db, timeseries)?))
    }
}
