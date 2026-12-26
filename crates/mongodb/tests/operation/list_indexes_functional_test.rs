//! Upstream: mongodb/mongodb tests/Operation/ListIndexesFunctionalTest.php

use php2rs_compatibility_tools::value::php_array;

use crate::support::*;

#[test]
fn testListIndexesForNewlyCreatedCollection() {
    let Some(fixture) =
        functional("ListIndexesFunctionalTest.testListIndexesForNewlyCreatedCollection")
    else {
        return;
    };
    fixture.insert_x1();
    let indexes = fixture.indexes();
    assert_eq!(1, indexes.len());
    for index in indexes {
        assert_eq!(php_array!["_id" => 1_i64], index.key());
    }
}

#[test]
fn testListIndexesForNonexistentCollection() {
    let Some(fixture) =
        functional("ListIndexesFunctionalTest.testListIndexesForNonexistentCollection")
    else {
        return;
    };
    assert_eq!(0, fixture.indexes().len());
}
