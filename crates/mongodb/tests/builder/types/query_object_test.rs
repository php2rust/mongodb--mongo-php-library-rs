//! Upstream: mongodb/mongodb tests/Builder/Type/QueryObjectTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{ObjectId, PackedArray, Timestamp, UtcDateTime};
use php2rs_mongodb_mongodb::builder::{
    BuilderEncoder, CombinedFieldQuery, Pipeline, QueryObject, query, stage,
};
use php2rs_mongodb_mongodb::codec::Encoder;

use crate::builder::support::{
    assert_invalid_argument, binary, decimal128, document, int64, object, regex, stub,
};

/// `$queryObject->queries`.
fn queries(query: &Value) -> &PhpArray {
    query
        .as_object()
        .and_then(|object| object.downcast_ref::<QueryObject>())
        .expect("a query object")
        .queries()
}

fn assert_encodes(value: &Value, expected: impl Into<Value>) -> Result<(), Thrown> {
    let encoded = BuilderEncoder::new().encode(value)?;
    let expected = expected.into();
    assert!(
        loose_equals(&encoded, &expected),
        "{encoded:?} is not {expected:?}"
    );
    Ok(())
}

#[test]
fn testEmptyQueryObject() -> Result<(), Thrown> {
    assert!(queries(&QueryObject::create(&php_array![])?).is_empty());
    Ok(())
}

#[test]
fn testEmptyArrayIsUnwrapped() -> Result<(), Thrown> {
    // An empty array given as a single argument must not become a "0" field.
    let query = QueryObject::create(&php_array![php_array![]])?;
    assert!(queries(&query).is_empty());
    Ok(())
}

#[test]
fn testEmptyArrayEncodesAsEmptyQuery() -> Result<(), Thrown> {
    assert_encodes(
        &Pipeline::new(&php_array![stage::r#match(php_array![php_array![]])?])?,
        php_array![object(php_array!["$match" => object(php_array![])])],
    )?;
    assert_encodes(
        &QueryObject::create(&php_array![php_array![]])?,
        object(php_array![]),
    )
}

#[test]
fn testPositionalQueriesAreMerged() -> Result<(), Thrown> {
    let both = || object(php_array!["foo" => 1, "bar" => 2]);
    let cases = [
        // empty object
        (php_array![object(php_array![])], object(php_array![])),
        // object
        (
            php_array![object(php_array!["foo" => 1])],
            object(php_array!["foo" => 1]),
        ),
        // multiple arrays
        (
            php_array![php_array!["foo" => 1], php_array!["bar" => 2]],
            both(),
        ),
        // multiple objects
        (
            php_array![
                object(php_array!["foo" => 1]),
                object(php_array!["bar" => 2])
            ],
            both(),
        ),
        // array with query operator
        (
            php_array![php_array!["$comment" => "foo"]],
            object(php_array!["$comment" => "foo"]),
        ),
        // query operator and array
        (
            php_array![query::comment("foo")?, php_array!["bar" => 2]],
            object(php_array!["$comment" => "foo", "bar" => 2]),
        ),
        // array and named argument
        (php_array![0 => php_array!["foo" => 1], "bar" => 2], both()),
    ];
    for (queries, expected) in cases {
        assert_encodes(&QueryObject::create(&queries)?, expected)?;
    }
    Ok(())
}

#[test]
fn testPositionalQueriesEncodeInStage() -> Result<(), Thrown> {
    assert_encodes(
        &Pipeline::new(&php_array![stage::r#match(php_array![object(
            php_array![]
        )])?])?,
        php_array![object(php_array!["$match" => object(php_array![])])],
    )?;
    assert_encodes(
        &Pipeline::new(&php_array![stage::r#match(php_array![
            php_array!["foo" => 1],
            php_array!["bar" => 2],
        ])?])?,
        php_array![object(
            php_array!["$match" => object(php_array!["foo" => 1, "bar" => 2])]
        )],
    )
}

#[test]
fn testPositionalScalarIsRejected() {
    assert_invalid_argument(
        QueryObject::create(&php_array![1]),
        "Expected a query object, an array or a stdClass, int given",
    );
}

#[test]
fn testPositionalFieldQueryOperatorIsRejected() -> Result<(), Thrown> {
    assert_invalid_argument(
        query::query(php_array![query::eq(1)?]),
        "Expected a query object, an array or a stdClass, MongoDB\\Builder\\Query\\EqOperator given",
    );
    Ok(())
}

#[test]
fn testPositionalBsonValueIsRejected() {
    assert_invalid_argument(
        query::query(php_array![int64(1)]),
        "Expected a query object, an array or a stdClass, MongoDB\\BSON\\Int64 given",
    );
}

#[test]
fn testNumericFieldNamesArePreserved() -> Result<(), Thrown> {
    assert_encodes(
        &query::query(php_array![php_array![1 => php_array!["$eq" => 2]]])?,
        object(php_array!["1" => php_array!["$eq" => 2]]),
    )?;
    assert_encodes(
        &query::query(php_array![php_array![0 => "x"]])?,
        object(php_array!["0" => "x"]),
    )
}

#[test]
fn testQueryOperatorAndFieldInSingleArray() -> Result<(), Thrown> {
    let fields = || php_array!["$and" => php_array![php_array!["x" => 1]], "status" => "active"];
    assert_encodes(&query::query(php_array![fields()])?, object(fields()))
}

#[test]
fn testDuplicateFieldInPositionalQueries() -> Result<(), Thrown> {
    let query = QueryObject::create(&php_array![php_array!["foo" => 1], php_array!["foo" => 2]])?;
    let thrown = BuilderEncoder::new()
        .encode(&query)
        .expect_err("a duplicate key");
    assert_eq!(thrown.class, "LogicException");
    assert_eq!(
        thrown.message.to_string_lossy(),
        "Duplicate key \"foo\" in query object"
    );
    Ok(())
}

#[test]
fn testShortCutQueryObject() -> Result<(), Thrown> {
    let query = stub("MongoDB\\Builder\\Type\\QueryInterface");
    assert_eq!(QueryObject::create(&php_array![query.clone()])?, query);
    Ok(())
}

fn provide_query_object_value() -> Result<Vec<(PhpArray, usize)>, Thrown> {
    let mut cases: Vec<(PhpArray, usize)> = [
        1.into(),
        1.1.into(),
        "bar".into(),
        true.into(),
        Value::Null,
        decimal128("1.1"),
        ObjectId::generate().object(),
        binary(b"foo", 0),
        regex("foo", ""),
        Value::new_object(UtcDateTime::now()),
        Value::new_object(Timestamp::new(1234, 5678)?),
        document(&php_array!["bar" => "baz"].into()),
        PackedArray::from_php(&php_array!["bar", "baz"])?.object(),
        object(php_array!["bar" => "baz"]),
        php_array!["bar", "baz"].into(),
        php_array!["$eq" => 1].into(),
        object(php_array!["$eq" => 1]),
        query::eq(1)?,
    ]
    .into_iter()
    .map(|value| (php_array!["foo" => value], 1))
    .collect();
    cases.extend([
        (php_array![1 => int64(1)], 1),
        (php_array![0 => query::comment("foo")?, "foo" => 1], 2),
        (php_array![1 => php_array![2, 3]], 1),
        (php_array![1 => php_array!["$eq" => 2]], 1),
    ]);
    Ok(cases)
}

#[test]
fn testCreateQueryObject() -> Result<(), Thrown> {
    for (value, count) in provide_query_object_value()? {
        assert_eq!(queries(&QueryObject::create(&value)?).len(), count);
    }
    Ok(())
}

#[test]
fn testCreateQueryObjectFromArray() -> Result<(), Thrown> {
    // The value is in an array, as if the user used an array instead of
    // variadic arguments.
    for (value, count) in provide_query_object_value()? {
        let query = QueryObject::create(&php_array![value])?;
        assert_eq!(queries(&query).len(), count);
    }
    Ok(())
}

#[test]
fn testFieldQueryList() -> Result<(), Thrown> {
    let query =
        QueryObject::create(&php_array!["foo" => php_array![query::gt(1)?, query::lt(5)?]])?;
    let combined = queries(&query)
        .get(&Key::from("foo"))
        .and_then(Value::as_object)
        .and_then(|object| object.downcast_ref::<CombinedFieldQuery>())
        .expect("a combined query");
    assert_eq!(combined.field_queries().len(), 2);
    Ok(())
}
