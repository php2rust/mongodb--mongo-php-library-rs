//! Upstream: mongodb/mongodb tests/Operation/DatabaseCommandFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_ext_mongodb::driver::Command;
use php2rs_mongodb_mongodb::operation::DatabaseCommand;

use crate::support::*;

#[test]
fn testSessionOption() {
    session_option(
        "DatabaseCommandFunctionalTest::testSessionOption",
        |f, options| {
            DatabaseCommand::new(&f.database, &j("{'ping': 1}"), options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

/// `provideCommandDocuments()`: each document, and a `Command` of it.
#[test]
fn testCommandDocuments() {
    let documents = [
        j("{'ping': 1}"),
        jo("{'ping': 1}"),
        bson_document(ja("{'ping': 1}")),
        document(ja("{'ping': 1}")),
    ]
    .map(|document| (document, Value::Int(1)));
    let test = "DatabaseCommandFunctionalTest::testCommandDocuments";
    documents_are_sent(test, "ping", &documents, |f, command| {
        DatabaseCommand::new(&f.database, command, &PhpArray::new())?.execute(&f.manager)?;
        Ok(())
    });
    documents_are_sent(test, "ping", &documents, |f, command| {
        let command = Command::new(command, &PhpArray::new())?;
        DatabaseCommand::from_command(&f.database, command, &PhpArray::new())?
            .execute(&f.manager)?;
        Ok(())
    });
}
