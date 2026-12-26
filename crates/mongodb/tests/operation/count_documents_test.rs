//! Upstream: mongodb/mongodb tests/Operation/CountDocumentsTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::operation::CountDocuments;

use crate::support::*;

fn collection() -> String {
    collection_name("CountDocumentsTest")
}

#[test]
fn testConstructorFilterArgumentTypeCheck() {
    document_argument_checks(|filter| {
        CountDocuments::new(&database_name(), &collection(), filter, &PhpArray::new())
    });
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("collation", invalid_document_values(false)),
            ("hint", invalid_hint_values()),
            ("limit", invalid_integer_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("readConcern", invalid_read_concern_values(false)),
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
            ("skip", invalid_integer_values(false)),
        ],
        |options| {
            CountDocuments::new(
                &database_name(),
                &collection(),
                &Value::Array(PhpArray::new()),
                options,
            )
        },
    );
}
