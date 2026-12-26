//! Upstream: mongodb/mongodb tests/Operation/DropIndexesTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::operation::DropIndexes;

use crate::support::*;

fn collection() -> String {
    collection_name("DropIndexesTest")
}

#[test]
fn testDropIndexShouldNotAllowEmptyIndexName() {
    expect_exception(
        DropIndexes::new(&database_name(), &collection(), "", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("maxTimeMS", invalid_integer_values(false)),
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| DropIndexes::new(&database_name(), &collection(), "*", options),
    );
}
