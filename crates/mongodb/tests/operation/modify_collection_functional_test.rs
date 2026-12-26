//! Upstream: mongodb/mongodb tests/Operation/ModifyCollectionFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::operation::ModifyCollection;

use crate::support::*;

#[test]
fn testCollMod() {
    let Some(fixture) = functional("ModifyCollectionFunctionalTest::testCollMod") else {
        return;
    };
    fixture.create_collection(&PhpArray::new());
    fixture.create_indexes(vec![ja(
        "{'key': {'lastAccess': 1}, 'expireAfterSeconds': 3}",
    )]);
    let result = ModifyCollection::new(
        &fixture.database,
        &fixture.collection,
        &ja("{'index': {'keyPattern': {'lastAccess': 1}, 'expireAfterSeconds': 1000}}"),
        &ja("{'typeMap': {'root': 'array', 'document': 'array'}}"),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
    assert!(same(&Value::Int(3), &at(&result, "expireAfterSeconds_old")));
    assert!(same(
        &Value::Int(1000),
        &at(&result, "expireAfterSeconds_new")
    ));
}
