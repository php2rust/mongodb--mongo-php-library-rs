//! `MongoDB\Operation\CountDocuments`: a count by aggregation (`$match`,
//! `$skip`, `$limit`, `$group`).
//!
//! Upstream: mongodb/mongodb src/Operation/CountDocuments.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use super::{Aggregate, Check, count_n, intersect, to_object};
use crate::exception;
use crate::functions::{is_document, option};

/// `MongoDB\Operation\CountDocuments`: a count by aggregation (`$match`,
/// `$skip`, `$limit`, `$group`).
#[derive(Debug, Clone)]
pub struct CountDocuments {
    aggregate: Aggregate,
}

impl CountDocuments {
    /// `new CountDocuments($databaseName, $collectionName, $filter,
    /// $options)`.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        filter: &Value,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        exception::document_argument(
            "MongoDB\\Operation\\CountDocuments::__construct",
            3,
            "filter",
            filter,
        )?;
        if !is_document(filter) {
            return Err(exception::expected_document_type("$filter", filter));
        }
        let check = Check(options);
        check.integer("limit")?;
        check.integer("skip")?;
        let aggregate_options = intersect(
            options,
            &[
                "collation",
                "comment",
                "hint",
                "maxTimeMS",
                "readConcern",
                "readPreference",
                "session",
            ],
        );
        let count_options = intersect(options, &["limit", "skip"]);
        let mut pipeline = vec![Value::Array(PhpArray::from_iter([(
            "$match",
            to_object(filter),
        )]))];
        if let Some(skip) = option(&count_options, "skip") {
            pipeline.push(Value::Array(PhpArray::from_iter([("$skip", skip.clone())])));
        }
        if let Some(limit) = option(&count_options, "limit") {
            pipeline.push(Value::Array(PhpArray::from_iter([(
                "$limit",
                limit.clone(),
            )])));
        }
        pipeline.push(Value::Array(PhpArray::from_iter([(
            "$group",
            Value::Array(PhpArray::from_iter([
                ("_id", Value::Int(1)),
                (
                    "n",
                    Value::Array(PhpArray::from_iter([("$sum", Value::Int(1))])),
                ),
            ])),
        )])));
        let aggregate = Aggregate::new(
            database_name,
            Some(collection_name),
            &PhpArray::list(pipeline),
            &aggregate_options,
        )?;
        Ok(Self { aggregate })
    }

    /// `execute($server)`: the count, 0 when nothing matched.
    pub fn execute(&self, manager: &Manager) -> Result<i64, Thrown> {
        let results = self.aggregate.execute(manager)?.to_array()?;
        if results.is_empty() {
            return Ok(0);
        }
        count_n(results.first())
    }
}
