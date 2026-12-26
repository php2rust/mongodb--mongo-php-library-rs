//! Upstream: mongodb/mongodb tests/Model/DatabaseInfoTest.php

use php2rs_compatibility_tools::value::{PhpObject, Value, php_array};
use php2rs_mongodb_mongodb::model::DatabaseInfo;

use crate::support::*;

fn full() -> DatabaseInfo {
    DatabaseInfo::new(php_array!["name" => "foo", "sizeOnDisk" => 1_048_576_i64, "empty" => false])
}

#[test]
fn testGetName() {
    assert_eq!("foo", DatabaseInfo::new(php_array!["name" => "foo"]).name());
}

#[test]
fn testGetSizeOnDisk() {
    assert_eq!(
        1_048_576,
        DatabaseInfo::new(php_array!["sizeOnDisk" => 1_048_576_i64]).size_on_disk()
    );
}

#[test]
fn testIsEmpty() {
    assert!(!DatabaseInfo::new(php_array!["empty" => false]).is_empty());
    assert!(DatabaseInfo::new(php_array!["empty" => true]).is_empty());
}

#[test]
fn testDebugInfo() {
    let expected = php_array!["name" => "foo", "sizeOnDisk" => 1_048_576_i64, "empty" => false];
    assert_eq!(expected, DatabaseInfo::new(expected.clone()).debug_info());
}

#[test]
fn testImplementsArrayAccess() {
    let info = DatabaseInfo::new(php_array!["name" => "foo"]);
    assert!(info.instance_of("ArrayAccess"));
    assert_has_key(&info, "name", true);
    assert!(same(&Value::from("foo"), &at(&info.object(), "name")));
}

#[test]
fn testOffsetSetCannotBeCalled() {
    assert_immutable(
        full().offset_set(Some(&Value::from("empty")), Value::Bool(true)),
        DatabaseInfo::CLASS,
    );
}

#[test]
fn testOffsetUnsetCannotBeCalled() {
    assert_immutable(
        full().offset_unset(&Value::from("empty")),
        DatabaseInfo::CLASS,
    );
}
