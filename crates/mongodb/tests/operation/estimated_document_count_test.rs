//! Upstream: mongodb/mongodb tests/Operation/EstimatedDocumentCountTest.php

use php2rs_mongodb_mongodb::operation::EstimatedDocumentCount;

use crate::support::*;

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("maxTimeMS", invalid_integer_values(false)),
            ("readConcern", invalid_read_concern_values(false)),
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
        ],
        |options| {
            EstimatedDocumentCount::new(
                &database_name(),
                &collection_name("EstimatedDocumentCountTest"),
                options,
            )
        },
    );
}
