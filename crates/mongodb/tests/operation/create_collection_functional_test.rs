//! Upstream: mongodb/mongodb tests/Operation/CreateCollectionFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::operation::CreateCollection;

use crate::support::*;

#[test]
fn testSessionOption() {
    session_option(
        "CreateCollectionFunctionalTest::testSessionOption",
        |f, options| {
            CreateCollection::new(&f.database, &f.collection, options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsOmitted() {
    default_write_concern_is_omitted(
        "CreateCollectionFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            CreateCollection::new(&f.database, &f.collection, options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}
