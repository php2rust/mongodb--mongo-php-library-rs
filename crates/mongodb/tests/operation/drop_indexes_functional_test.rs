//! Upstream: mongodb/mongodb tests/Operation/DropIndexesFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, php_array};
use php2rs_mongodb_mongodb::model::IndexInfo;
use php2rs_mongodb_mongodb::operation::DropIndexes;

use crate::support::*;

fn drop_indexes(fixture: &Functional, name: &str) {
    DropIndexes::new(
        &fixture.database,
        &fixture.collection,
        name,
        &PhpArray::new(),
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap();
}

#[track_caller]
fn assert_deleted(fixture: &Functional, names: &[&str]) {
    for index in fixture.indexes() {
        assert!(
            !names.contains(&index.name().as_str()),
            "The \"{}\" index should have been deleted",
            index.name()
        );
    }
}

#[test]
fn testDropOneIndexByName() {
    let Some(fixture) = functional("DropIndexesFunctionalTest.testDropOneIndexByName") else {
        return;
    };
    let names = fixture.create_indexes(vec![php_array!["key" => php_array!["x" => 1_i64]]]);
    assert_eq!("x_1", names[0]);
    fixture.assert_index_exists("x_1");
    drop_indexes(&fixture, "x_1");
    assert_deleted(&fixture, &["x_1"]);
}

#[test]
fn testDropAllIndexesByWildcard() {
    let Some(fixture) = functional("DropIndexesFunctionalTest.testDropAllIndexesByWildcard") else {
        return;
    };
    let names = fixture.create_indexes(vec![
        php_array!["key" => php_array!["x" => 1_i64]],
        php_array!["key" => php_array!["y" => 1_i64]],
    ]);
    assert_eq!(vec!["x_1", "y_1"], names);
    fixture.assert_index_exists("x_1");
    fixture.assert_index_exists("y_1");
    drop_indexes(&fixture, "*");
    assert_deleted(&fixture, &["x_1", "y_1"]);
}

/// The index is named by an `IndexInfo` (its `__toString()`).
#[test]
fn testDropByIndexInfo() {
    let Some(fixture) = functional("DropIndexesFunctionalTest.testDropByIndexInfo") else {
        return;
    };
    let info = IndexInfo::new(php_array![
        "v" => 1_i64,
        "key" => php_array!["x" => 1_i64],
        "name" => "x_1",
        "ns" => "foo.bar",
    ]);
    let names = fixture.create_indexes(vec![php_array!["key" => php_array!["x" => 1_i64]]]);
    assert_eq!("x_1", names[0]);
    fixture.assert_index_exists("x_1");
    drop_indexes(&fixture, &info.to_php_string().to_string_lossy());
    assert_deleted(&fixture, &["x_1"]);
}

#[test]
fn testSessionOption() {
    session_option(
        "DropIndexesFunctionalTest::testSessionOption",
        |f, options| {
            f.create_indexes(vec![ja("{'key': {'x': 1}}")]);
            DropIndexes::new(&f.database, &f.collection, "*", options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsOmitted() {
    default_write_concern_is_omitted(
        "DropIndexesFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            f.create_indexes(vec![ja("{'key': {'x': 1}}")]);
            DropIndexes::new(&f.database, &f.collection, "x_1", options)?.execute(&f.manager)?;
            Ok(())
        },
    );
}
