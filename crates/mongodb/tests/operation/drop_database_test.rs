//! Upstream: mongodb/mongodb tests/Operation/DropDatabaseTest.php

use php2rs_mongodb_mongodb::operation::DropDatabase;

use crate::support::*;

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("session", invalid_session_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| DropDatabase::new(&database_name(), options),
    );
}
