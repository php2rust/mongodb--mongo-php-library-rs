//! Upstream: mongodb/mongodb tests/Model/ChangeStreamIteratorTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::Cursor;
use php2rs_mongodb_mongodb::model::ChangeStreamIterator;
use php2rs_mongodb_mongodb::operation::Find;

use crate::support::*;

const LOGIC_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\LogicException";

/// `setUp()`: a capped collection.
fn set_up(test: &str) -> Option<Functional> {
    let fixture = functional(test)?;
    fixture.create_collection(&ja("{'capped': true, 'size': 8192}"));
    Some(fixture)
}

/// `$this->collection->find($filter, ['cursorType' => Find::TAILABLE])`.
fn tailable(fixture: &Functional, filter: &str) -> Cursor {
    fixture
        .collection()
        .find(&j(filter), &php_array!["cursorType" => Find::TAILABLE])
        .unwrap()
        .inner()
        .clone()
}

fn event(id: i64) -> Value {
    jv(
        "{'_id': {'resumeToken': '?0'}, 'x': '?0'}",
        &[Value::Int(id)],
    )
}

/// `assertNoCommandExecuted()` around `$iterator->rewind()`.
#[track_caller]
fn rewind_without_command(iterator: &mut ChangeStreamIterator) {
    assert!(observe(|| iterator.rewind().unwrap()).is_empty());
}

#[test]
fn testInitialResumeToken() {
    let Some(fixture) = set_up("ChangeStreamIteratorTest::testInitialResumeToken") else {
        return;
    };
    let iterator = |token: Option<Value>| {
        let cursor = fixture
            .collection()
            .find(&j("[]"), &PhpArray::new())
            .unwrap()
            .inner()
            .clone();
        ChangeStreamIterator::new(cursor, 0, token, None).unwrap()
    };
    assert!(iterator(None).resume_token().is_none());
    for token in [j("{'resumeToken': 1}"), jo("{'resumeToken': 2}")] {
        assert_same_document(
            &token,
            iterator(Some(token.clone())).resume_token().unwrap(),
        );
    }
}

/// The scalars of upstream's provider are PHP `TypeError`s of the
/// constructor's `array|object|null` type.
#[test]
fn testInitialResumeTokenArgumentTypeCheck() {
    let Some(fixture) = set_up("ChangeStreamIteratorTest::testInitialResumeTokenArgumentTypeCheck")
    else {
        return;
    };
    document_argument_checks(|token| {
        ChangeStreamIterator::new(tailable(&fixture, "[]"), 0, Some(token.clone()), None)
    });
}

#[test]
fn testPostBatchResumeTokenIsReturnedForLastElementInFirstBatch() {
    let Some(fixture) = set_up(
        "ChangeStreamIteratorTest::testPostBatchResumeTokenIsReturnedForLastElementInFirstBatch",
    ) else {
        return;
    };
    fixture.insert(&[event(1), event(2)]);
    let post_batch_token = jo("{'resumeToken': 'pb'}");
    let mut iterator = ChangeStreamIterator::new(
        tailable(&fixture, "[]"),
        2,
        None,
        Some(post_batch_token.clone()),
    )
    .unwrap();

    rewind_without_command(&mut iterator);
    assert!(iterator.valid());
    assert_same_document(&j("{'resumeToken': 1}"), iterator.resume_token().unwrap());
    assert_same_document(&event(1), &iterator.current().unwrap());

    iterator.next().unwrap();
    assert!(iterator.valid());
    assert_same_document(&post_batch_token, iterator.resume_token().unwrap());
    assert_same_document(&event(2), &iterator.current().unwrap());
}

#[test]
fn testRewindIsNopWhenFirstBatchIsEmpty() {
    let Some(fixture) = set_up("ChangeStreamIteratorTest::testRewindIsNopWhenFirstBatchIsEmpty")
    else {
        return;
    };
    fixture.insert(&[event(1)]);
    let cursor = tailable(&fixture, "{'x': {'$gt': 1}}");
    let mut iterator = ChangeStreamIterator::new(cursor, 0, None, None).unwrap();

    rewind_without_command(&mut iterator);
    assert!(!iterator.valid());

    fixture.insert(&[event(2)]);
    iterator.next().unwrap();
    assert!(iterator.valid());
    assert_same_document(&event(2), &iterator.current().unwrap());
    expect_exception(iterator.rewind(), LOGIC_EXCEPTION);
}

#[test]
fn testRewindAdvancesWhenFirstBatchIsNotEmpty() {
    let Some(fixture) =
        set_up("ChangeStreamIteratorTest::testRewindAdvancesWhenFirstBatchIsNotEmpty")
    else {
        return;
    };
    fixture.insert(&[event(1)]);
    let mut iterator = ChangeStreamIterator::new(tailable(&fixture, "[]"), 1, None, None).unwrap();

    rewind_without_command(&mut iterator);
    assert!(iterator.valid());
    assert_same_document(&event(1), &iterator.current().unwrap());

    fixture.insert(&[event(2)]);
    iterator.next().unwrap();
    assert!(iterator.valid());
    assert_same_document(&event(2), &iterator.current().unwrap());
    expect_exception(iterator.rewind(), LOGIC_EXCEPTION);
}
