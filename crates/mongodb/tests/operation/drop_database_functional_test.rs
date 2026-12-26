//! Upstream: mongodb/mongodb tests/Operation/DropDatabaseFunctionalTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::operation::{DropDatabase, ListDatabases};

use crate::support::*;

#[track_caller]
fn assert_database_does_not_exist(fixture: &Functional) {
    let databases = ListDatabases::new(&PhpArray::new())
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
    assert!(
        databases
            .iter()
            .all(|database| database.name() != fixture.database),
        "Database {} exists on the server",
        fixture.database
    );
}

#[test]
fn testDropExistingDatabase() {
    let database = own_database("DropExistingDatabase");
    let Some(fixture) = functional_in(
        &database,
        "DropDatabaseFunctionalTest.testDropExistingDatabase",
    ) else {
        return;
    };
    fixture.insert_x1();
    fixture.drop_database();
    assert_database_does_not_exist(&fixture);
}

#[test]
fn testDropNonexistentDatabase() {
    let database = own_database("DropNonexistentDatabase");
    let Some(fixture) = functional_in(
        &database,
        "DropDatabaseFunctionalTest.testDropNonexistentDatabase",
    ) else {
        return;
    };
    fixture.drop_database();
    assert_database_does_not_exist(&fixture);
    fixture.drop_database();
}

#[test]
fn testSessionOption() {
    session_option(
        "DropDatabaseFunctionalTest::testSessionOption",
        |f, options| {
            DropDatabase::new(&own_database("DropDatabaseOptions"), options)?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsOmitted() {
    default_write_concern_is_omitted(
        "DropDatabaseFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            DropDatabase::new(&own_database("DropDatabaseOptions"), options)?
                .execute(&f.manager)?;
            Ok(())
        },
    );
}
