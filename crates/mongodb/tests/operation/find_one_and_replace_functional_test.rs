//! Upstream: mongodb/mongodb tests/Operation/FindOneAndReplaceFunctionalTest.php

use php2rs_compatibility_tools::value::php_array;
use php2rs_mongodb_mongodb::operation::FindOneAndReplace;

use crate::fixtures::{TestObject, test_document_codec};
use crate::support::*;

#[test]
fn testFindAndReplaceOneWithCodec() {
    let Some(fixture) =
        functional("FindOneAndReplaceFunctionalTest::testFindAndReplaceOneWithCodec")
    else {
        return;
    };
    fixture.create_test_objects(1);
    let commands = observe(|| {
        let result = FindOneAndReplace::new(
            &fixture.database,
            &fixture.collection,
            &j("{'_id': 1}"),
            &TestObject::fixture(1).with_foo("baz").object(),
            &php_array!["codec" => test_document_codec()],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
        assert_decoded(&[1], &[result]);
    });
    assert_equals(
        &jo("{'_id': 1, 'x': {'foo': 'baz'}, 'encoded': true}"),
        &commands[0].at("update").unwrap(),
    );
}
