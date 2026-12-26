//! Upstream: mongodb/mongodb tests/Builder/Expression/SimilarityValidationTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Operator, Optional, expression};
use php2rs_mongodb_mongodb::model::BsonArray;

use crate::builder::support::assert_invalid_argument;

fn provide_wrong_item_count() -> Vec<Value> {
    let bson_array = |values: PhpArray| Value::new_object(BsonArray::new(values));
    vec![
        php_array![].into(),
        php_array!["$a"].into(),
        php_array!["$a", "$b", "$c"].into(),
        bson_array(php_array!["$a"]),
        bson_array(php_array!["$a", "$b", "$c"]),
    ]
}

fn assert_rejected(call: impl Fn(Value) -> Result<Value, Thrown>) {
    for vectors in provide_wrong_item_count() {
        assert_invalid_argument(call(vectors), "Expected exactly 2 items for $vectors");
    }
}

fn vectors(operator: &Value) -> Value {
    operator
        .as_object()
        .and_then(|operator| operator.downcast_ref::<Operator>())
        .expect("an operator")
        .get("vectors")
}

#[test]
fn testSimilarityCosineRejectsWrongVectorCount() {
    assert_rejected(|vectors| expression::similarity_cosine(vectors, Optional::Undefined));
}

#[test]
fn testSimilarityDotProductRejectsWrongVectorCount() {
    assert_rejected(|vectors| expression::similarity_dot_product(vectors, Optional::Undefined));
}

#[test]
fn testSimilarityEuclideanRejectsWrongVectorCount() {
    assert_rejected(|vectors| expression::similarity_euclidean(vectors, Optional::Undefined));
}

#[test]
fn testSimilarityCosineAcceptsExactlyTwoItems() -> Result<(), Thrown> {
    let operator = expression::similarity_cosine(php_array!["$a", "$b"], Optional::Undefined)?;
    assert_eq!(vectors(&operator), php_array!["$a", "$b"].into());
    Ok(())
}

#[test]
fn testSimilarityCosineAcceptsBSONArrayWithTwoItems() -> Result<(), Thrown> {
    let array = Value::new_object(BsonArray::new(php_array!["$a", "$b"]));
    let operator = expression::similarity_cosine(array.clone(), Optional::Undefined)?;
    assert_eq!(vectors(&operator), array);
    Ok(())
}
