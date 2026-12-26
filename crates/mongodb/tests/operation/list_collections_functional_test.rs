//! Upstream: mongodb/mongodb tests/Operation/ListCollectionsFunctionalTest.php tests/Command/ListCollectionsTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::model::CollectionInfo;
use php2rs_mongodb_mongodb::operation::ListCollections;

use crate::support::*;

fn list(fixture: &Functional, options: &PhpArray) -> Vec<CollectionInfo> {
    ListCollections::new(&fixture.database, options)
        .unwrap()
        .execute(&fixture.manager)
        .unwrap()
}

#[test]
fn testListCollectionsForNewlyCreatedDatabase() {
    let database = own_database("ListCollectionsNewlyCreated");
    let Some(fixture) = functional_in(
        &database,
        "ListCollectionsFunctionalTest.testListCollectionsForNewlyCreatedDatabase",
    ) else {
        return;
    };
    fixture.drop_database();
    fixture.insert_x1();
    let collections = list(
        &fixture,
        &php_array!["filter" => php_array!["name" => fixture.collection.as_str()]],
    );
    assert_eq!(1, collections.len());
    for collection in collections {
        assert_eq!(fixture.collection, collection.name());
    }
    fixture.drop_database();
}

#[test]
fn testListCollectionsForNonexistentDatabase() {
    let database = own_database("ListCollectionsNonexistent");
    let Some(fixture) = functional_in(
        &database,
        "ListCollectionsFunctionalTest.testListCollectionsForNonexistentDatabase",
    ) else {
        return;
    };
    fixture.drop_database();
    assert_eq!(0, list(&fixture, &PhpArray::new()).len());
}

#[test]
fn testIdIndexAndInfo() {
    let Some(fixture) = functional("ListCollectionsFunctionalTest.testIdIndexAndInfo") else {
        return;
    };
    fixture.insert_x1();
    let collections = list(
        &fixture,
        &php_array!["filter" => php_array!["name" => fixture.collection.as_str()]],
    );
    for collection in collections {
        assert!(collection.info().get(&Key::from("readOnly")).is_some());
        let id_index = collection.id_index();
        assert!(same(&Value::Int(2), id_index.get(&Key::from("v")).unwrap()));
        assert_eq!(
            Some(&Value::Array(php_array!["_id" => 1_i64])),
            id_index.get(&Key::from("key"))
        );
        assert!(same(
            &Value::from("_id_"),
            id_index.get(&Key::from("name")).unwrap()
        ));
    }
}

#[test]
fn testSessionOption() {
    session_option(
        "ListCollectionsFunctionalTest::testSessionOption",
        |f, options| {
            ListCollections::new(&f.database, options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testAuthorizedCollectionsOption() {
    boolean_option(
        "ListCollectionsFunctionalTest::testAuthorizedCollectionsOption",
        "authorizedCollections",
        |f, options| {
            ListCollections::new(&f.database, options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("authorizedCollections", invalid_boolean_values(false)),
            ("filter", invalid_document_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("session", invalid_session_values(false)),
        ],
        |options| ListCollections::new("db", options),
    );
}
