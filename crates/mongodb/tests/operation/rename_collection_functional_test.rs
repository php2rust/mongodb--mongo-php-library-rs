//! Upstream: mongodb/mongodb tests/Operation/RenameCollectionFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::{FindOne, InsertOne, RenameCollection};

use crate::support::*;

/// `setUp()`: the target `<collection>.renamed` is dropped too.
fn set_up(test: &str) -> Option<(Functional, String)> {
    let fixture = functional(test)?;
    let to = format!("{}.renamed", fixture.collection);
    fixture.drop_collection(&to);
    Some((fixture, to))
}

fn insert_id1(fixture: &Functional, collection: &str) {
    let result = InsertOne::new(
        &fixture.database,
        collection,
        &Value::Array(php_array!["_id" => 1_i64]),
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_eq!(1, result.inserted_count().unwrap());
}

fn rename(fixture: &Functional, to: &str) -> Result<(), php2rs_compatibility_tools::value::Thrown> {
    RenameCollection::new(
        &fixture.database,
        &fixture.collection,
        &fixture.database,
        to,
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
}

#[test]
fn testRenameCollectionToNonexistentTarget() {
    let Some((fixture, to)) =
        set_up("RenameCollectionFunctionalTest.testRenameCollectionToNonexistentTarget")
    else {
        return;
    };
    insert_id1(&fixture, &fixture.collection);
    rename(&fixture, &to).unwrap();
    fixture.assert_collection_exists(&fixture.collection, false);
    fixture.assert_collection_exists(&to, true);
    let document = FindOne::new(
        &fixture.database,
        &to,
        &Value::Array(PhpArray::new()),
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_same_document(&Value::Array(php_array!["_id" => 1_i64]), &document);
    fixture.drop_collection(&to);
}

#[test]
fn testRenameCollectionExistingTarget() {
    let Some((fixture, to)) =
        set_up("RenameCollectionFunctionalTest.testRenameCollectionExistingTarget")
    else {
        return;
    };
    insert_id1(&fixture, &fixture.collection);
    insert_id1(&fixture, &to);
    let thrown = expect_exception(
        rename(&fixture, &to),
        "MongoDB\\Driver\\Exception\\CommandException",
    );
    assert_eq!(48, thrown.code);
    fixture.drop_collection(&to);
}

#[test]
fn testRenameNonexistentCollection() {
    let Some((fixture, to)) =
        set_up("RenameCollectionFunctionalTest.testRenameNonexistentCollection")
    else {
        return;
    };
    let thrown = expect_exception(
        rename(&fixture, &to),
        "MongoDB\\Driver\\Exception\\CommandException",
    );
    assert_eq!(26, thrown.code);
}
