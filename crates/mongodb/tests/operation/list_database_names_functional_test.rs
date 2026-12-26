//! Upstream: mongodb/mongodb tests/Operation/ListDatabaseNamesFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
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

#[test]
fn testSessionOption() {
    session_option(
        "ListDatabaseNamesFunctionalTest::testSessionOption",
        |f, options| {
            ListDatabaseNames::new(options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testAuthorizedDatabasesOption() {
    boolean_option(
        "ListDatabaseNamesFunctionalTest::testAuthorizedDatabasesOption",
        "authorizedDatabases",
        |f, options| {
            ListDatabaseNames::new(options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testListDatabaseNames() {
    let Some(fixture) = functional("ListDatabaseNamesFunctionalTest::testListDatabaseNames") else {
        return;
    };
    fixture.insert_x1();
    let mut names = Vec::new();
    let commands = observe(|| {
        names = ListDatabaseNames::new(&PhpArray::new())
            .unwrap()
            .execute(&fixture.manager)
            .unwrap();
    });
    assert!(commands[0].at("authorizedDatabases").is_none());
    assert_is_true(commands[0].at("nameOnly"));
    assert!(names.contains(&Value::from(fixture.database.as_str())));
}
