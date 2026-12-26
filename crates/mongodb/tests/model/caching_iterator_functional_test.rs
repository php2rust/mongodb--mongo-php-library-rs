//! Upstream: mongodb/mongodb tests/Model/CachingIteratorFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::model::CachingIterator;

use crate::support::*;

fn caching_iterator(test: &str, documents: &[Value]) -> Option<CachingIterator> {
    let fixture = functional(test)?;
    if !documents.is_empty() {
        fixture.insert(documents);
    }
    let cursor = fixture
        .collection()
        .find(&j("[]"), &PhpArray::new())
        .unwrap();
    Some(CachingIterator::new(cursor.php_iterator()).unwrap())
}

#[track_caller]
fn assert_at_end(iterator: &CachingIterator) {
    assert!(!iterator.valid().unwrap());
    assert!(iterator.current().unwrap().is_null());
    assert!(iterator.key().unwrap().is_null());
}

#[test]
fn testEmptyCursor() {
    let Some(iterator) = caching_iterator("CachingIteratorFunctionalTest::testEmptyCursor", &[])
    else {
        return;
    };
    assert_eq!(0, iterator.count().unwrap());
    iterator.rewind().unwrap();
    assert_at_end(&iterator);
}

#[test]
fn testCursor() {
    let documents = [j("{'_id': 1}"), j("{'_id': 2}")];
    let Some(iterator) = caching_iterator("CachingIteratorFunctionalTest::testCursor", &documents)
    else {
        return;
    };
    assert_eq!(2, iterator.count().unwrap());
    iterator.rewind().unwrap();
    for key in 0..2 {
        assert!(iterator.valid().unwrap());
        assert!(!iterator.current().unwrap().is_null());
        assert!(same(&Value::Int(key), &iterator.key().unwrap()));
        iterator.next().unwrap();
    }
    assert_at_end(&iterator);
}
