//! Upstream: mongodb/mongodb tests/Operation/ReplaceOneFunctionalTest.php

use php2rs_compatibility_tools::value::php_array;
use php2rs_mongodb_mongodb::operation::ReplaceOne;

use crate::fixtures::{TestObject, test_document_codec};
use crate::support::*;

#[test]
fn testReplaceOneWithCodec() {
    let Some(fixture) = functional("ReplaceOneFunctionalTest::testReplaceOneWithCodec") else {
        return;
    };
    let commands = observe(|| {
        ReplaceOne::new(
            &fixture.database,
            &fixture.collection,
            &j("{'x': 1}"),
            &TestObject::fixture(1).object(),
            &php_array!["codec" => test_document_codec()],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
    });
    assert_equals(&encoded_fixture(1), &commands[0].at("updates.0.u").unwrap());
}
