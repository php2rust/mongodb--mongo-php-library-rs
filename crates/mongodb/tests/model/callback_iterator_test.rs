//! Upstream: mongodb/mongodb tests/Model/CallbackIteratorTest.php

use php2rs_compatibility_tools::value::iteration::{PairsIterator, PhpIterator};
use php2rs_compatibility_tools::value::{Thrown, Value, ops};
use php2rs_mongodb_mongodb::model::CallbackIterator;

fn pairs(pairs: &[(Value, i64)]) -> PairsIterator {
    PairsIterator::new(
        pairs
            .iter()
            .map(|(key, value)| (key.clone(), Value::Int(*value)))
            .collect(),
    )
}

#[expect(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "the signature of a CallbackIterator callback"
)]
fn double(value: Value, _key: Value) -> Result<Value, Thrown> {
    Ok(Value::Int(ops::to_int(&value) * 2))
}

fn iterator_to_array(mut iterator: CallbackIterator) -> Vec<(Value, Value)> {
    let mut items = Vec::new();
    iterator.rewind().unwrap();
    while iterator.valid().unwrap() {
        items.push((iterator.key().unwrap(), iterator.current().unwrap()));
        iterator.next().unwrap();
    }
    items
}

#[test]
fn testIteration() {
    let list = [(Value::Int(0), 1), (Value::Int(1), 2), (Value::Int(2), 3)];
    let hash = [
        (Value::from("a"), 1),
        (Value::from("b"), 2),
        (Value::from("c"), 3),
    ];
    let doubled_list = vec![
        (Value::Int(0), Value::Int(2)),
        (Value::Int(1), Value::Int(4)),
        (Value::Int(2), Value::Int(6)),
    ];
    let doubled_hash = vec![
        (Value::from("a"), Value::Int(2)),
        (Value::from("b"), Value::Int(4)),
        (Value::from("c"), Value::Int(6)),
    ];
    // A closure, which also sees the inner key.
    let closure = CallbackIterator::new(
        Box::new(pairs(&list)),
        Box::new(|value, key| {
            assert!(matches!(key, Value::Int(0..=2)));
            double(value, key)
        }),
    );
    assert_eq!(doubled_list, iterator_to_array(closure));
    // A callable.
    assert_eq!(
        doubled_list,
        iterator_to_array(CallbackIterator::new(
            Box::new(pairs(&list)),
            Box::new(double)
        ))
    );
    // A hash, whose keys are kept.
    assert_eq!(
        doubled_hash,
        iterator_to_array(CallbackIterator::new(
            Box::new(pairs(&hash)),
            Box::new(double)
        ))
    );
}
