//! Upstream: mongodb/mongodb tests/Database/CollectionManagementFunctionalTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::model::CollectionInfo;

use crate::support::*;

fn info(fixture: &Functional, name: &str) -> CollectionInfo {
    fixture
        .database()
        .list_collections(&PhpArray::new())
        .unwrap()
        .into_iter()
        .find(|info| info.name() == name)
        .unwrap_or_else(|| panic!("no collection {name}"))
}

#[test]
fn testCreateCollection() {
    let test = "CollectionManagementFunctionalTest::testCreateCollection";
    let Some(fixture) = functional(test) else {
        return;
    };
    let basic = format!("{}.basic", fixture.collection);
    let capped = format!("{}.capped", fixture.collection);
    fixture.drop_collection(&basic);
    fixture.drop_collection(&capped);

    fixture
        .database()
        .create_collection(&basic, &PhpArray::new())
        .unwrap();
    assert!(!info(&fixture, &basic).is_capped());

    fixture
        .database()
        .create_collection(
            &capped,
            &ja("{'capped': true, 'max': 100, 'size': 1048576}"),
        )
        .unwrap();
    let info = info(&fixture, &capped);
    assert!(info.is_capped());
    assert_eq!(Some(100), info.capped_max());
    assert_eq!(Some(1_048_576), info.capped_size());
}

#[test]
fn testDropCollection() {
    let test = "CollectionManagementFunctionalTest::testDropCollection";
    let Some(fixture) = functional(test) else {
        return;
    };
    fixture.insert(&[j("{'x': 1}")]);
    fixture
        .database()
        .drop_collection(&fixture.collection, &PhpArray::new())
        .unwrap();
    fixture.assert_collection_count(0);
}

/// Creates the collection of `test`.
fn created(test: &str) -> Option<Functional> {
    let fixture = functional(test)?;
    fixture
        .database()
        .create_collection(&fixture.collection, &PhpArray::new())
        .unwrap();
    Some(fixture)
}

fn name_filter(fixture: &Functional) -> PhpArray {
    jav(
        "{'filter': {'name': '?0'}}",
        &[fixture.collection.as_str().into()],
    )
}

#[test]
fn testListCollections() {
    let test = "CollectionManagementFunctionalTest::testListCollections";
    if let Some(fixture) = created(test) {
        info(&fixture, &fixture.collection);
    }
}

#[test]
fn testListCollectionsWithFilter() {
    let test = "CollectionManagementFunctionalTest::testListCollectionsWithFilter";
    let Some(fixture) = created(test) else {
        return;
    };
    let collections = fixture
        .database()
        .list_collections(&name_filter(&fixture))
        .unwrap();
    assert_eq!(1, collections.len());
    assert_eq!(fixture.collection, collections[0].name());
}

#[test]
fn testListCollectionNames() {
    let test = "CollectionManagementFunctionalTest::testListCollectionNames";
    let Some(fixture) = created(test) else {
        return;
    };
    let names = fixture
        .database()
        .list_collection_names(&PhpArray::new())
        .unwrap();
    assert!(names.contains(&fixture.collection));
}

#[test]
fn testListCollectionNamesWithFilter() {
    let test = "CollectionManagementFunctionalTest::testListCollectionNamesWithFilter";
    let Some(fixture) = created(test) else {
        return;
    };
    let names = fixture
        .database()
        .list_collection_names(&name_filter(&fixture))
        .unwrap();
    assert_eq!([fixture.collection.clone()], names.as_slice());
}
