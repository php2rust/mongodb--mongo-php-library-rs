//! Upstream: mongodb/mongodb tests/Operation/ListDatabasesFunctionalTest.php tests/Command/ListDatabasesTest.php

use php2rs_compatibility_tools::value::{PhpArray, php_array};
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

#[test]
fn testSessionOption() {
    session_option(
        "ListDatabasesFunctionalTest::testSessionOption",
        |f, options| {
            ListDatabases::new(options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testAuthorizedDatabasesOption() {
    boolean_option(
        "ListDatabasesFunctionalTest::testAuthorizedDatabasesOption",
        "authorizedDatabases",
        |f, options| {
            ListDatabases::new(options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testListDatabases() {
    let Some(fixture) = functional("ListDatabasesFunctionalTest::testListDatabases") else {
        return;
    };
    fixture.insert_x1();
    let mut databases = Vec::new();
    let commands = observe(|| {
        databases = ListDatabases::new(&PhpArray::new())
            .unwrap()
            .execute(&fixture.manager)
            .unwrap();
    });
    assert!(commands[0].at("authorizedDatabases").is_none());
    assert!(
        databases
            .iter()
            .any(|database| database.name() == fixture.database)
    );
}

/// `nameOnly` belongs to the command: each of the two operations sets it.
#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("authorizedDatabases", invalid_boolean_values(false)),
            ("filter", invalid_document_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("session", invalid_session_values(false)),
        ],
        ListDatabases::new,
    );
}
