//! Upstream: mongodb/mongodb tests/Model/CollectionInfoTest.php

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value, php_array};
use php2rs_mongodb_mongodb::model::CollectionInfo;

use crate::support::*;

fn capped() -> PhpArray {
    php_array!["capped" => true, "size" => 1_048_576_i64]
}

#[test]
fn testGetBasicInformation() {
    let view_info = CollectionInfo::new(php_array![
        "name" => "foo",
        "type" => "view",
        "options" => capped(),
        "info" => php_array!["readOnly" => true],
        "idIndex" => php_array!["idIndex" => true],
    ]);
    assert_eq!("foo", view_info.name());
    assert!(view_info.is_view());
    assert_eq!(capped(), view_info.options());
    assert_eq!(php_array!["readOnly" => true], view_info.info());
    assert_eq!(php_array!["idIndex" => true], view_info.id_index());
    let view = view_info.object();
    assert!(same(&Value::from("foo"), &at(&view, "name")));
    assert!(same(&Value::from("view"), &at(&view, "type")));
    assert!(same(&Value::Array(capped()), &at(&view, "options")));
    assert!(same(
        &Value::Array(php_array!["readOnly" => true]),
        &at(&view, "info")
    ));
    assert!(same(
        &Value::Array(php_array!["idIndex" => true]),
        &at(&view, "idIndex")
    ));
    let collection_info = CollectionInfo::new(php_array!["name" => "bar", "type" => "collection"]);
    assert!(!collection_info.is_view());
}

#[test]
fn testMissingFields() {
    let info = CollectionInfo::new(php_array!["name" => "foo", "type" => "view"]);
    assert_eq!(PhpArray::new(), info.options());
    assert_has_key(&info, "options", false);
    assert_eq!(PhpArray::new(), info.info());
    assert_has_key(&info, "info", false);
    assert_eq!(PhpArray::new(), info.id_index());
    assert_has_key(&info, "idIndex", false);
}

#[test]
fn testCappedCollectionMethods() {
    let info = CollectionInfo::new(php_array!["name" => "foo"]);
    assert!(!info.is_capped());
    assert_eq!(None, info.capped_max());
    assert_eq!(None, info.capped_size());
    let info = CollectionInfo::new(php_array!["name" => "foo", "options" => capped()]);
    assert!(info.is_capped());
    assert_eq!(None, info.capped_max());
    assert_eq!(Some(1_048_576), info.capped_size());
    let mut options = capped();
    options.insert("max", Value::Int(100));
    let info = CollectionInfo::new(php_array!["name" => "foo", "options" => options]);
    assert!(info.is_capped());
    assert_eq!(Some(100), info.capped_max());
    assert_eq!(Some(1_048_576), info.capped_size());
}

#[test]
fn testDebugInfo() {
    let expected = php_array!["name" => "foo", "options" => capped()];
    assert_eq!(expected, CollectionInfo::new(expected.clone()).debug_info());
}

#[test]
fn testImplementsArrayAccess() {
    let info = CollectionInfo::new(php_array!["name" => "foo"]);
    assert!(info.instance_of("ArrayAccess"));
    assert_has_key(&info, "name", true);
    assert!(same(&Value::from("foo"), &at(&info.object(), "name")));
}

#[test]
fn testOffsetSetCannotBeCalled() {
    let info = CollectionInfo::new(php_array!["name" => "foo", "options" => capped()]);
    assert_immutable(
        info.offset_set(
            Some(&Value::from("options")),
            Value::Array(php_array!["capped" => false]),
        ),
        CollectionInfo::CLASS,
    );
}

#[test]
fn testOffsetUnsetCannotBeCalled() {
    let info = CollectionInfo::new(php_array!["name" => "foo", "options" => capped()]);
    assert_immutable(
        info.offset_unset(&Value::from("options")),
        CollectionInfo::CLASS,
    );
}
