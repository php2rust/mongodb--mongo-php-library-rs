//! Upstream: mongodb/mongodb tests/Operation/RenameCollectionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::operation::RenameCollection;

use crate::support::*;

#[test]
fn testConstructorOptionTypeChecks() {
    let collection = collection_name("RenameCollectionTest");
    option_type_checks(
        vec![
            ("dropTarget", invalid_boolean_values(false)),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| {
            RenameCollection::new(
                &database_name(),
                &collection,
                &database_name(),
                &format!("{collection}.renamed"),
                options,
            )
        },
    );
}

#[test]
fn testConstructorDatabaseAndCollectionNameChecks() {
    let names = [
        ("foo.bar", "coll", "db", "coll"),
        ("foo\0bar", "coll", "db", "coll"),
        ("db", "foo\0bar", "db", "coll"),
        ("db", "coll", "foo.bar", "coll"),
        ("db", "coll", "foo\0bar", "coll"),
        ("db", "coll", "db", "foo\0bar"),
    ];
    for (from_database, from_collection, to_database, to_collection) in names {
        expect_exception(
            RenameCollection::new(
                from_database,
                from_collection,
                to_database,
                to_collection,
                &PhpArray::new(),
            ),
            INVALID_ARGUMENT,
        );
    }
}
