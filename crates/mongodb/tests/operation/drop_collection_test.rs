//! Upstream: mongodb/mongodb tests/Operation/DropCollectionTest.php

use php2rs_mongodb_mongodb::operation::DropCollection;

use crate::support::*;

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| {
            DropCollection::new(
                &database_name(),
                &collection_name("DropCollectionTest"),
                options,
            )
        },
    );
}
