//! Upstream: mongodb/mongodb tests/Operation/ListDatabasesFunctionalTest.php

use php2rs_compatibility_tools::value::php_array;
use php2rs_mongodb_mongodb::operation::ListDatabases;

use crate::support::*;

#[test]
fn testFilterOption() {
    let Some(fixture) = functional("ListDatabasesFunctionalTest.testFilterOption") else {
        return;
    };
    fixture.insert_x1();
    let databases = ListDatabases::new(
        &php_array!["filter" => php_array!["name" => fixture.database.as_str()]],
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_eq!(1, databases.len());
    for database in databases {
        assert_eq!(fixture.database, database.name());
    }
}
