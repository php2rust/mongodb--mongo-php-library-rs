//! Upstream: mongodb/mongodb tests/Operation/CreateEncryptedCollectionTest.php tests/Operation/DropEncryptedCollectionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_mongodb_mongodb::operation::{CreateEncryptedCollection, DropEncryptedCollection};

use crate::support::*;

#[test]
fn testCreateConstructorOptionTypeChecks() {
    // 'encryptedFields is required'
    expect_exception(
        CreateEncryptedCollection::new("db", "coll", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
    option_type_checks(
        vec![("encryptedFields", invalid_document_values(false))],
        |options| CreateEncryptedCollection::new("db", "coll", options),
    );
}

#[test]
fn testDropConstructorOptionTypeChecks() {
    // 'encryptedFields is required'
    expect_exception(
        DropEncryptedCollection::new("db", "coll", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
    option_type_checks(
        vec![("encryptedFields", invalid_document_values(false))],
        |options| DropEncryptedCollection::new("db", "coll", options),
    );
}
