//! Upstream: mongodb/mongodb tests/Model/IndexInfoTest.php

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value, php_array};
use php2rs_mongodb_mongodb::model::IndexInfo;

use crate::support::*;

/// The getters every test checks: version, key, name and the five flags
/// (2dsphere, sparse, text, TTL, unique).
#[track_caller]
fn assert_info(info: &IndexInfo, version: i64, key: &PhpArray, name: &str, flags: [bool; 5]) {
    assert_eq!(version, info.version());
    assert_eq!(*key, info.key());
    assert_eq!(name, info.name());
    assert_eq!(
        flags,
        [
            info.is_2d_sphere(),
            info.is_sparse(),
            info.is_text(),
            info.is_ttl(),
            info.is_unique()
        ]
    );
}

fn x_1() -> IndexInfo {
    IndexInfo::new(php_array!["v" => 1_i64, "key" => php_array!["x" => 1_i64], "name" => "x_1"])
}

#[test]
fn testBasicIndex() {
    assert_info(&x_1(), 1, &php_array!["x" => 1_i64], "x_1", [false; 5]);
}

#[test]
fn testSparseIndex() {
    let info = IndexInfo::new(php_array![
        "v" => 1_i64, "key" => php_array!["y" => 1_i64], "name" => "y_sparse", "sparse" => true,
    ]);
    assert_info(
        &info,
        1,
        &php_array!["y" => 1_i64],
        "y_sparse",
        [false, true, false, false, false],
    );
}

#[test]
fn testUniqueIndex() {
    let info = IndexInfo::new(php_array![
        "v" => 1_i64, "key" => php_array!["z" => 1_i64], "name" => "z_unique", "unique" => true,
    ]);
    assert_info(
        &info,
        1,
        &php_array!["z" => 1_i64],
        "z_unique",
        [false, false, false, false, true],
    );
}

#[test]
fn testTtlIndex() {
    let info = IndexInfo::new(php_array![
        "v" => 1_i64, "key" => php_array!["z" => 1_i64], "name" => "z_unique", "expireAfterSeconds" => 100_i64,
    ]);
    assert_info(
        &info,
        1,
        &php_array!["z" => 1_i64],
        "z_unique",
        [false, false, false, true, false],
    );
    assert_has_key(&info, "expireAfterSeconds", true);
    assert!(same(
        &Value::Int(100),
        &at(&info.object(), "expireAfterSeconds")
    ));
}

#[test]
fn testDebugInfo() {
    let expected = php_array!["v" => 1_i64, "key" => php_array!["x" => 1_i64], "name" => "x_1"];
    assert_eq!(expected, IndexInfo::new(expected.clone()).debug_info());
}

#[test]
fn testImplementsArrayAccess() {
    let info = x_1();
    assert!(info.instance_of("ArrayAccess"));
    assert_has_key(&info, "name", true);
    assert!(same(&Value::from("x_1"), &at(&info.object(), "name")));
}

#[test]
fn testOffsetSetCannotBeCalled() {
    assert_immutable(
        x_1().offset_set(Some(&Value::from("v")), Value::Int(2)),
        IndexInfo::CLASS,
    );
}

#[test]
fn testOffsetUnsetCannotBeCalled() {
    assert_immutable(x_1().offset_unset(&Value::from("v")), IndexInfo::CLASS);
}

#[test]
fn testIs2dSphere() {
    let info = IndexInfo::new(php_array![
        "v" => 2_i64, "key" => php_array!["pos" => "2dsphere"], "name" => "pos_2dsphere",
    ]);
    assert_info(
        &info,
        2,
        &php_array!["pos" => "2dsphere"],
        "pos_2dsphere",
        [true, false, false, false, false],
    );
}

#[test]
fn testIsText() {
    let info = IndexInfo::new(php_array![
        "v" => 2_i64, "key" => php_array!["_fts" => "text", "_ftsx" => 1_i64], "name" => "title_text_description_text",
    ]);
    assert_info(
        &info,
        2,
        &php_array!["_fts" => "text", "_ftsx" => 1_i64],
        "title_text_description_text",
        [false, false, true, false, false],
    );
}
