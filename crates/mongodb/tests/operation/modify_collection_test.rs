//! Upstream: mongodb/mongodb tests/Operation/ModifyCollectionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::operation::ModifyCollection;

use crate::support::*;

#[test]
fn testConstructorEmptyCollectionOptions() {
    expect_exception_message(
        ModifyCollection::new("db", "coll", &PhpArray::new(), &PhpArray::new()),
        INVALID_ARGUMENT,
        "$collectionOptions is empty",
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    // Upstream gives empty collection options, which hide the option
    // checks: this test does both.
    for collection_options in [PhpArray::new(), ja("{'validator': {}}")] {
        option_type_checks(
            vec![
                ("session", invalid_session_values(false)),
                ("typeMap", invalid_array_values(false)),
                ("writeConcern", invalid_write_concern_values(false)),
            ],
            |options| ModifyCollection::new("db", "coll", &collection_options, options),
        );
    }
}
