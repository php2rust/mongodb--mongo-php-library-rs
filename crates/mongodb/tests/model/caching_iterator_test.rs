//! Upstream: mongodb/mongodb tests/Model/CachingIteratorTest.php

use php2rs_compatibility_tools::value::iteration::{Generator, PhpIterator};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::model::CachingIterator;

/// `getTraversable($items)`: a generator of the items, throwing at an
/// `Err` item.
fn traversable(items: Vec<Result<i64, &'static str>>) -> Generator {
    Generator::new(items.into_iter().enumerate().map(|(key, item)| {
        item.map(|item| (Value::Int(i64::try_from(key).unwrap()), Value::Int(item)))
            .map_err(|message| Thrown::new("Exception", message, 0))
    }))
}

/// `getNonUniqueTraversable($items)`: every key is `0`.
fn non_unique_traversable(items: Vec<i64>) -> Generator {
    Generator::new(
        items
            .into_iter()
            .map(|item| Ok((Value::Int(0), Value::Int(item)))),
    )
}

fn caching(items: Vec<i64>) -> CachingIterator {
    CachingIterator::new(Box::new(traversable(items.into_iter().map(Ok).collect()))).unwrap()
}

/// `iterator_to_array($iterator)`: later keys overwrite earlier ones.
fn iterator_to_array(iterator: &CachingIterator) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in iterator.to_vec().unwrap() {
        array.insert(Key::from_value(&key).unwrap(), value);
    }
    array
}

/// `foreach ($iterator as $key => $item)` until `body` returns `false`.
fn foreach(iterator: &CachingIterator, mut body: impl FnMut(Value, Value) -> bool) {
    iterator.rewind().unwrap();
    while iterator.valid().unwrap() {
        if !body(iterator.key().unwrap(), iterator.current().unwrap()) {
            return;
        }
        iterator.next().unwrap();
    }
}

#[test]
fn testTraversingGeneratorConsumesIt() {
    let generator = traversable(vec![Ok(1), Ok(2), Ok(3)]);
    let mut items = Vec::new();
    let mut iterator = generator.iterator().unwrap().unwrap();
    iterator.rewind().unwrap();
    while iterator.valid().unwrap() {
        items.push(iterator.current().unwrap());
        iterator.next().unwrap();
    }
    assert_eq!(vec![Value::Int(1), Value::Int(2), Value::Int(3)], items);
    let Some(Err(thrown)) = generator.iterator() else {
        panic!("a closed generator cannot be traversed");
    };
    assert_eq!(
        "Cannot traverse an already closed generator",
        thrown.message.to_string_lossy()
    );
}

#[test]
fn testConstructorRewinds() {
    let iterator = caching(vec![1, 2, 3]);
    assert!(iterator.valid().unwrap());
    assert_eq!(Value::Int(0), iterator.key().unwrap());
    assert_eq!(Value::Int(1), iterator.current().unwrap());
}

#[test]
fn testIteration() {
    let iterator = caching(vec![1, 2, 3]);
    let mut expected_key = 0;
    let mut expected_item = 1;
    foreach(&iterator, |key, item| {
        assert_eq!(Value::Int(expected_key), key);
        assert_eq!(Value::Int(expected_item), item);
        expected_key += 1;
        expected_item += 1;
        true
    });
    assert!(!iterator.valid().unwrap());
}

#[test]
fn testIterationWithEmptySet() {
    let iterator = caching(Vec::new());
    iterator.rewind().unwrap();
    assert!(!iterator.valid().unwrap());
}

#[test]
fn testPartialIterationDoesNotExhaust() {
    let iterator = CachingIterator::new(Box::new(traversable(vec![
        Ok(1),
        Ok(2),
        Err("the third item throws"),
    ])))
    .unwrap();
    let mut expected_key = 0;
    let mut expected_item = 1;
    foreach(&iterator, |key, item| {
        assert_eq!(Value::Int(expected_key), key);
        assert_eq!(Value::Int(expected_item), item);
        expected_key += 1;
        expected_item += 1;
        key != Value::Int(1)
    });
    assert!(iterator.valid().unwrap());
}

#[test]
fn testRewindAfterPartialIteration() {
    let iterator = caching(vec![1, 2, 3]);
    iterator.rewind().unwrap();
    assert!(iterator.valid().unwrap());
    assert_eq!(Value::Int(0), iterator.key().unwrap());
    assert_eq!(Value::Int(1), iterator.current().unwrap());
    iterator.next().unwrap();
    assert_eq!(
        php_array![1_i64, 2_i64, 3_i64],
        iterator_to_array(&iterator)
    );
}

#[test]
fn testCount() {
    assert_eq!(3, caching(vec![1, 2, 3]).count().unwrap());
}

#[test]
fn testCountAfterPartialIteration() {
    let iterator = caching(vec![1, 2, 3]);
    iterator.rewind().unwrap();
    assert!(iterator.valid().unwrap());
    assert_eq!(Value::Int(0), iterator.key().unwrap());
    assert_eq!(Value::Int(1), iterator.current().unwrap());
    iterator.next().unwrap();
    assert_eq!(3, iterator.count().unwrap());
}

#[test]
fn testCountDoesNotMovePosition() {
    let iterator = caching(vec![1, 2, 3]);
    iterator.next().unwrap();
    assert_eq!(3, iterator.count().unwrap());
    assert!(iterator.valid().unwrap());
    assert_eq!(Value::Int(1), iterator.key().unwrap());
    assert_eq!(Value::Int(2), iterator.current().unwrap());
    iterator.next().unwrap();
    assert_eq!(Value::Int(2), iterator.key().unwrap());
    assert_eq!(Value::Int(3), iterator.current().unwrap());
    iterator.next().unwrap();
    assert!(!iterator.valid().unwrap());
}

#[test]
fn testCountDuringIteration() {
    let iterator = caching(vec![1, 2, 3, 4]);
    let mut items = PhpArray::new();
    let mut counts = Vec::new();
    foreach(&iterator, |key, item| {
        items.insert(Key::from_value(&key).unwrap(), item);
        counts.push(iterator.count().unwrap());
        true
    });
    assert_eq!(php_array![1_i64, 2_i64, 3_i64, 4_i64], items);
    assert_eq!(vec![4, 4, 4, 4], counts);
    assert_eq!(
        php_array![1_i64, 2_i64, 3_i64, 4_i64],
        iterator_to_array(&iterator)
    );
}

#[test]
fn testCountWithEmptySet() {
    assert_eq!(0, caching(Vec::new()).count().unwrap());
}

/// An iterator whose `valid()` is true only at position 0, whatever its
/// items.
#[derive(Debug, Default)]
struct WrongIterator {
    i: i64,
}

impl PhpIterator for WrongIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.i = 0;
        Ok(())
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.i == 0)
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(Value::Int(self.i))
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(Value::Int(self.i))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.i += 1;
        Ok(())
    }
}

#[test]
fn testWithWrongIterator() {
    let iterator = CachingIterator::new(Box::new(WrongIterator::default())).unwrap();
    assert_eq!(1, iterator.count().unwrap());
}

#[test]
fn testCountNonUniqueKeys() {
    let iterator = CachingIterator::new(Box::new(non_unique_traversable(vec![1, 2, 3]))).unwrap();
    assert_eq!(3, iterator.count().unwrap());
}

#[test]
fn testIterationNonUniqueKeys() {
    let iterator = CachingIterator::new(Box::new(non_unique_traversable(vec![1, 2, 3]))).unwrap();
    let mut expected_item = 1;
    foreach(&iterator, |key, item| {
        assert_eq!(Value::Int(0), key);
        assert_eq!(Value::Int(expected_item), item);
        expected_item += 1;
        true
    });
    assert!(!iterator.valid().unwrap());
}
