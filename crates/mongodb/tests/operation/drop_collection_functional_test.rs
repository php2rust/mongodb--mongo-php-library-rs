//! Upstream: mongodb/mongodb tests/Operation/DropCollectionFunctionalTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::operation::DropCollection;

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

#[test]
fn testSessionOption() {
    session_option(
        "DropCollectionFunctionalTest::testSessionOption",
        |f, options| {
            DropCollection::new(&f.database, &f.collection, options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsOmitted() {
    default_write_concern_is_omitted(
        "DropCollectionFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            DropCollection::new(&f.database, &f.collection, options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}
