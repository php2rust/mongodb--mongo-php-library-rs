//! Upstream: mongodb/mongodb tests/Operation/DropCollectionFunctionalTest.php

use php_value::PhpArray;
use php2rust_mongodb::operation::DropCollection;

use crate::support::*;

#[test]
fn testDropExistingCollection() {
    let Some(fixture) = functional("DropCollectionFunctionalTest.testDropExistingCollection")
    else {
        return;
    };
    fixture.insert_x1();
    DropCollection::new(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
    fixture.assert_collection_exists(&fixture.collection, false);
}

#[test]
fn testDropNonexistentCollection() {
    let Some(fixture) = functional("DropCollectionFunctionalTest.testDropNonexistentCollection")
    else {
        return;
    };
    fixture.assert_collection_exists(&fixture.collection, false);
    DropCollection::new(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
}
