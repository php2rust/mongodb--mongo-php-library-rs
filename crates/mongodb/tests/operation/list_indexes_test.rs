//! Upstream: mongodb/mongodb tests/Operation/ListIndexesTest.php

use php2rs_mongodb_mongodb::operation::ListIndexes;

use crate::support::*;

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("maxTimeMS", invalid_integer_values(false)),
            ("session", invalid_session_values(false)),
        ],
        |options| {
            ListIndexes::new(
                &database_name(),
                &collection_name("ListIndexesTest"),
                options,
            )
        },
    );
}
