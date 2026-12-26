//! Upstream: mongodb/mongodb tests/Operation/DatabaseCommandTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::DatabaseCommand;

use crate::support::*;

#[test]
fn testConstructorCommandArgumentTypeCheck() {
    document_argument_checks(|command| {
        DatabaseCommand::new(&database_name(), command, &PhpArray::new())
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
            ("typeMap", invalid_array_values(false)),
        ],
        |options| {
            DatabaseCommand::new(
                &database_name(),
                &Value::Array(php_array!["ping" => 1_i64]),
                options,
            )
        },
    );
}
