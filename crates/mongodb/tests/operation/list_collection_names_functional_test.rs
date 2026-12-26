//! Upstream: mongodb/mongodb tests/Operation/ListCollectionNamesFunctionalTest.php

use php2rs_compatibility_tools::value::php_array;
use php2rs_mongodb_mongodb::operation::ListCollectionNames;

use crate::support::*;

#[test]
fn testListCollectionNamesForNewlyCreatedDatabase() {
    let database = own_database("ListCollectionNamesNewlyCreated");
    let Some(fixture) = functional_in(
        &database,
        "ListCollectionNamesFunctionalTest.testListCollectionNamesForNewlyCreatedDatabase",
    ) else {
        return;
    };
    fixture.drop_database();
    fixture.insert_x1();
    let names = ListCollectionNames::new(
        &fixture.database,
        &php_array!["filter" => php_array!["name" => fixture.collection.as_str()]],
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_eq!(vec![fixture.collection.clone()], names);
    fixture.drop_database();
}
