//! `MongoDB\Builder\Query`: the factory of the query operators, and the
//! objects that combine them.
//!
//! Upstream: mongodb/mongodb src/Builder/Query.php src/Builder/Type/CombinedFieldQuery.php src/Builder/Type/QueryObject.php

use std::collections::HashSet;

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, PhpString, Thrown, Value};
use php2rs_ext_mongodb::bson::Regex;

use super::operator::{Argument, Operator};
pub use super::operators::query::*;
use super::types::{FIELD_QUERY_INTERFACE, QUERY_INTERFACE, accept, instance_of, is_a, type_error};
use crate::exception;

const QUERY_TYPES: &str =
    "QueryInterface|FieldQueryInterface|Type|stdClass|array|string|int|float|bool|null";

/// PHP's name of the closure that receives each field query.
const FLATTEN: &str = "MongoDB\\Builder\\Type\\CombinedFieldQuery::{closure:MongoDB\\Builder\\Type\\CombinedFieldQuery::__construct():49}";

fn check_types(function: &str, arguments: PhpArray) -> Result<PhpArray, Thrown> {
    for (index, value) in arguments.values().enumerate() {
        accept(QUERY_TYPES, value.clone())
            .map_err(|value| type_error(function, index + 1, None, QUERY_TYPES, &value))?;
    }
    Ok(arguments)
}

/// `fieldQuery(...$query)`: combines operators for the same field.
pub fn field_query(query: impl Into<PhpArray>) -> Result<Value, Thrown> {
    let query = check_types("MongoDB\\Builder\\Query::fieldQuery", query.into())?;
    CombinedFieldQuery::new(&query)
}

/// `query(...$query)`: a query object, from query operators and fields.
pub fn query(query: impl Into<PhpArray>) -> Result<Value, Thrown> {
    let query = check_types("MongoDB\\Builder\\Query::query", query.into())?;
    QueryObject::create(&query)
}

/// `regex($regex, $flags)`: documents where the value matches a regular
/// expression, given as a pattern with flags or as a [`Regex`] without.
pub fn regex(regex: impl Argument, flags: Option<&str>) -> Result<Value, Thrown> {
    let regex = accept("Regex|string", regex.into()).map_err(|value| {
        type_error(
            "MongoDB\\Builder\\Query::regex",
            1,
            Some("regex"),
            "Regex|string",
            &value,
        )
    })?;
    let regex = if let Value::String(pattern) = &regex {
        Value::new_object(Regex::new(
            pattern.as_bytes(),
            flags.unwrap_or_default().as_bytes(),
        )?)
    } else if flags.is_some() {
        return Err(exception::invalid_argument(
            "Regex flags must be specified as part of the Regex object",
        ));
    } else {
        regex
    };
    generated_regex(regex)
}

/// `MongoDB\Builder\Type\CombinedFieldQuery`: operators for the same
/// field.
#[derive(Debug, Clone, PartialEq)]
pub struct CombinedFieldQuery {
    field_queries: PhpArray,
}

impl CombinedFieldQuery {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Type\\CombinedFieldQuery";

    /// `new CombinedFieldQuery($fieldQueries)`: each operator can be there
    /// one time only.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the object is a PHP value, as the operators are"
    )]
    pub fn new(field_queries: &PhpArray) -> Result<Value, Thrown> {
        if !field_queries.is_list() {
            return Err(exception::invalid_argument(
                "Expected filters to be a list, invalid array given.",
            ));
        }
        let mut flat = Vec::with_capacity(field_queries.len());
        for query in field_queries.values() {
            accept(QUERY_TYPES, query.clone())
                .map_err(|value| type_error(FLATTEN, 2, Some("fieldQuery"), QUERY_TYPES, &value))?;
            match combined(query) {
                Some(nested) => flat.extend(nested.field_queries.values().cloned()),
                None => flat.push(query.clone()),
            }
        }
        let mut seen = HashSet::new();
        for query in &flat {
            let operator = operator_name(query)?;
            if !seen.insert(operator.clone()) {
                return Err(exception::invalid_argument(format!(
                    "Duplicate operator \"{}\" detected",
                    operator.to_string_lossy()
                )));
            }
        }
        Ok(Value::new_object(Self {
            field_queries: PhpArray::list(flat),
        }))
    }

    /// `$fieldQueries`.
    pub const fn field_queries(&self) -> &PhpArray {
        &self.field_queries
    }
}

fn combined(value: &Value) -> Option<&CombinedFieldQuery> {
    value.as_object()?.downcast_ref::<CombinedFieldQuery>()
}

fn operator(value: &Value) -> Option<&Operator> {
    value.as_object()?.downcast_ref::<Operator>()
}

/// The name of a field query's operator: an operator object, or a document
/// with one key that starts with `$`.
fn operator_name(query: &Value) -> Result<PhpString, Thrown> {
    if let Some(operator) = operator(query).filter(|_| instance_of(query, FIELD_QUERY_INTERFACE)) {
        return Ok(operator.name().unwrap_or_default().into());
    }
    let fields = match query {
        Value::Array(array) => array.clone(),
        Value::Object(object) if object.downcast_ref::<StdClass>().is_some() => object.properties(),
        other => {
            return Err(exception::invalid_argument(format!(
                "Expected filters to be a list of field query operators, array or stdClass, {} given",
                other.debug_type()
            )));
        }
    };
    let (1, Some((key, _))) = (fields.len(), fields.first()) else {
        return Err(exception::invalid_argument(format!(
            "Operator must contain exactly one key, {} given",
            fields.len()
        )));
    };
    match key.as_str() {
        Some(name) if name.as_bytes().starts_with(b"$") => Ok(name.clone()),
        _ => Err(exception::invalid_argument(format!(
            "Operator must contain exactly one key starting with $, \"{}\" given",
            String::from_utf8_lossy(&key.bytes())
        ))),
    }
}

impl PhpObject for CombinedFieldQuery {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        php_array!["fieldQueries" => self.field_queries.clone()]
    }

    fn instance_of(&self, class: &str) -> bool {
        is_a(FIELD_QUERY_INTERFACE, class)
    }
}

/// `MongoDB\Builder\Type\QueryObject`: a query with fields and query
/// operators.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryObject {
    queries: PhpArray,
}

/// The array holds fields, not the arguments of a variadic function.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Arguments,
    FieldMap,
}

impl QueryObject {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Type\\QueryObject";

    /// `QueryObject::create($queries)`: a single query is itself.
    pub fn create(queries: &PhpArray) -> Result<Value, Thrown> {
        if queries.len() == 1
            && let Some(query) = queries.get(&Key::from(0))
            && instance_of(query, QUERY_INTERFACE)
        {
            return Ok(query.clone());
        }
        Self::with_shape(queries, Shape::Arguments)
    }

    fn with_shape(arguments: &PhpArray, mut shape: Shape) -> Result<Value, Thrown> {
        let mut arguments = arguments.clone();
        // A single array that is not an operator holds the fields: the
        // caller did not use variadic arguments.
        if shape == Shape::Arguments
            && arguments.len() == 1
            && let Some(Value::Array(fields)) = arguments.get(&Key::from(0))
            && fields
                .first()
                .is_none_or(|(key, _)| !key.bytes().starts_with(b"$"))
        {
            arguments = fields.clone();
            shape = Shape::FieldMap;
        }
        if arguments
            .first()
            .is_none_or(|(key, _)| *key != Key::from(0))
        {
            shape = Shape::FieldMap;
        }
        let mut seen = HashSet::new();
        let mut queries = PhpArray::new();
        for (field_path, query) in &arguments {
            if instance_of(query, QUERY_INTERFACE) {
                if let Some(operator) = operator(query)
                    && let Some(name) = operator.name()
                    && !seen.insert(name)
                {
                    return Err(exception::invalid_argument(format!(
                        "Query operator \"{name}\" cannot be used multiple times in the same query."
                    )));
                }
                push(&mut queries, query.clone())?;
                continue;
            }
            // A positional argument that is not a query operator is a query
            // document, whose fields are merged.
            if shape == Shape::Arguments && field_path.as_str().is_none() {
                let fields = match query {
                    Value::Array(array) => array.clone(),
                    Value::Object(object) if object.downcast_ref::<StdClass>().is_some() => {
                        object.properties()
                    }
                    other => {
                        return Err(exception::invalid_argument(format!(
                            "Expected a query object, an array or a stdClass, {} given",
                            other.debug_type()
                        )));
                    }
                };
                push(&mut queries, Self::with_shape(&fields, Shape::FieldMap)?)?;
                continue;
            }
            let query = match query {
                Value::Array(list) if is_list_of_filters(list) => match list.first() {
                    Some((_, only)) if list.len() == 1 => only.clone(),
                    _ => CombinedFieldQuery::new(list)?,
                },
                other => other.clone(),
            };
            queries.insert(field_path.clone(), query);
        }
        Ok(Value::new_object(Self { queries }))
    }

    /// `$queries`.
    pub const fn queries(&self) -> &PhpArray {
        &self.queries
    }
}

/// `$queries[] = $query`.
fn push(queries: &mut PhpArray, query: Value) -> Result<(), Thrown> {
    queries.push(query).map(drop).map_err(|_| {
        Thrown::new(
            "Error",
            "Cannot add element to the array as the next element is already occupied",
            0,
        )
    })
}

fn is_list_of_filters(values: &PhpArray) -> bool {
    values.is_list()
        && values
            .values()
            .any(|value| instance_of(value, FIELD_QUERY_INTERFACE))
}

impl PhpObject for QueryObject {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        php_array!["queries" => self.queries.clone()]
    }

    fn instance_of(&self, class: &str) -> bool {
        is_a(QUERY_INTERFACE, class)
    }
}
