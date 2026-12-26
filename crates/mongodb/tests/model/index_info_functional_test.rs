//! Upstream: mongodb/mongodb tests/Model/IndexInfoFunctionalTest.php

use php2rs_mongodb_mongodb::model::IndexInfo;

use crate::support::*;

/// Creates an index on `key`: its info is the second one of the list.
fn created_index(test: &str, key: &str) -> Option<IndexInfo> {
    let fixture = functional(test)?;
    let collection = fixture.collection();
    let name = collection.create_index(&j(key), &ja("[]")).unwrap();
    let index = collection.list_indexes(&ja("[]")).unwrap().remove(1);
    assert_eq!(name, index.name());
    Some(index)
}

#[test]
fn testIs2dSphere() {
    let Some(index) = created_index(
        "IndexInfoFunctionalTest::testIs2dSphere",
        "{'pos': '2dsphere'}",
    ) else {
        return;
    };
    assert!(index.is_2d_sphere());
    let version = at(&index.object(), "2dsphereIndexVersion");
    assert!(matches!(
        version,
        php2rs_compatibility_tools::value::Value::Int(3..)
    ));
}

#[test]
fn testIsText() {
    let Some(index) = created_index("IndexInfoFunctionalTest::testIsText", "{'x': 'text'}") else {
        return;
    };
    assert!(index.is_text());
    let index = index.object();
    assert_equals(&j("'english'"), &at(&index, "default_language"));
    assert_equals(&j("'language'"), &at(&index, "language_override"));
    assert_equals(&j("3"), &at(&index, "textIndexVersion"));
    assert_same_document(&j("{'x': 1}"), &at(&index, "weights"));
}
