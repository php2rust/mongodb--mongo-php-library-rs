//! Upstream: mongodb/mongodb tests/Builder/Type/CombinedFieldQueryTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::builder::{CombinedFieldQuery, query};

use crate::builder::support::{assert_invalid_argument, object};

/// `$fieldQueries->fieldQueries`.
fn field_queries(query: &Value) -> &PhpArray {
    query
        .as_object()
        .and_then(|object| object.downcast_ref::<CombinedFieldQuery>())
        .expect("a combined query")
        .field_queries()
}

#[test]
fn testEmpty() -> Result<(), Thrown> {
    let query = CombinedFieldQuery::new(&php_array![])?;
    assert_eq!(field_queries(&query), &PhpArray::new());
    Ok(())
}

#[test]
fn testSupportedTypes() -> Result<(), Thrown> {
    let query = CombinedFieldQuery::new(&php_array![
        query::eq(1)?,
        php_array!["$gt" => 1],
        object(php_array!["$lt" => 1]),
    ])?;
    assert_eq!(field_queries(&query).len(), 3);
    Ok(())
}

#[test]
fn testFlattenCombinedFieldQueries() -> Result<(), Thrown> {
    let query = CombinedFieldQuery::new(&php_array![
        CombinedFieldQuery::new(&php_array![
            CombinedFieldQuery::new(&php_array![
                php_array!["$lt" => 1],
                CombinedFieldQuery::new(&php_array![])?,
            ])?,
            php_array!["$gt" => 1],
        ])?,
        php_array!["$gte" => 1],
    ])?;
    assert_eq!(field_queries(&query).len(), 3);
    Ok(())
}

#[test]
fn testRejectInvalidFieldQueries() {
    let list = "Expected filters to be a list of field query operators, array or stdClass";
    let two = "Operator must contain exactly one key, 2 given";
    let none = "Operator must contain exactly one key, 0 given";
    let prefix = "Operator must contain exactly one key starting with $, \"eq\" given";
    let cases: [(Value, String); 11] = [
        (1.into(), format!("{list}, int given")),
        (1.1.into(), format!("{list}, float given")),
        ("foo".into(), format!("{list}, string given")),
        (true.into(), format!("{list}, bool given")),
        (Value::Null, format!("{list}, null given")),
        (php_array![].into(), none.to_owned()),
        (php_array!["$eq" => 1, "$ne" => 2].into(), two.to_owned()),
        (php_array!["eq" => 1].into(), prefix.to_owned()),
        (object(php_array![]), none.to_owned()),
        (object(php_array!["$eq" => 1, "$ne" => 2]), two.to_owned()),
        (object(php_array!["eq" => 1]), prefix.to_owned()),
    ];
    for (invalid, message) in cases {
        assert_invalid_argument(CombinedFieldQuery::new(&php_array![invalid]), &message);
    }
}

#[test]
fn testRejectDuplicateOperator() -> Result<(), Thrown> {
    for (queries, operator) in [
        (php_array![php_array!["$eq" => 1], query::eq(2)?], "$eq"),
        (
            php_array![object(php_array!["$gt" => 1]), query::gt(2)?],
            "$gt",
        ),
        (
            php_array![object(php_array!["$ne" => 1]), php_array!["$ne" => 2]],
            "$ne",
        ),
    ] {
        assert_invalid_argument(
            CombinedFieldQuery::new(&queries),
            &format!("Duplicate operator \"{operator}\" detected"),
        );
    }
    Ok(())
}
