//! Upstream: mongodb/mongodb tests/Operation/CreateCollectionTest.php

use php2rs_compatibility_tools::value::php_array;
use php2rs_mongodb_mongodb::operation::CreateCollection;

use crate::support::*;

fn collection() -> String {
    collection_name("CreateCollectionTest")
}

#[test]
fn testConstructorPipelineOptionMustBeAList() {
    expect_exception_message(
        CreateCollection::new(
            &database_name(),
            &collection(),
            &php_array!["pipeline" => php_array![1_i64 => php_array!["$match" => php_array!["x" => 1_i64]]]],
        ),
        INVALID_ARGUMENT,
        "\"pipeline\" option is not a valid aggregation pipeline",
    );
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("capped", invalid_boolean_values(false)),
            (
                "changeStreamPreAndPostImages",
                invalid_document_values(false),
            ),
            ("clusteredIndex", invalid_document_values(false)),
            ("collation", invalid_document_values(false)),
            ("encryptedFields", invalid_document_values(false)),
            ("expireAfterSeconds", invalid_integer_values(false)),
            ("indexOptionDefaults", invalid_document_values(false)),
            ("max", invalid_integer_values(false)),
            ("maxTimeMS", invalid_integer_values(false)),
            ("pipeline", invalid_array_values(false)),
            ("session", invalid_session_values(false)),
            ("size", invalid_integer_values(false)),
            ("storageEngine", invalid_document_values(false)),
            ("timeseries", invalid_document_values(false)),
            ("validationAction", invalid_string_values(false)),
            ("validationLevel", invalid_string_values(false)),
            ("validator", invalid_document_values(false)),
            ("viewOn", invalid_string_values(false)),
            ("writeConcern", invalid_write_concern_values(false)),
        ],
        |options| CreateCollection::new(&database_name(), &collection(), options),
    );
}
