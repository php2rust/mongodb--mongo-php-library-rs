//! Upstream: mongodb/mongodb tests/Operation/ListDatabaseNamesFunctionalTest.php

use php2rs_compatibility_tools::value::{Value, php_array};
use php2rs_mongodb_mongodb::operation::ListDatabaseNames;

use crate::support::*;

#[test]
fn testFilterOption() {
    let Some(fixture) = functional("ListDatabaseNamesFunctionalTest.testFilterOption") else {
        return;
    };
    fixture.insert_x1();
    let names = ListDatabaseNames::new(
        &php_array!["filter" => php_array!["name" => fixture.database.as_str()]],
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert_eq!(1, names.len());
    for name in names {
        assert!(same(&Value::from(fixture.database.as_str()), &name));
    }
}
