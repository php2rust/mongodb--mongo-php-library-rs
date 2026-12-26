//! Upstream: mongodb/mongodb tests/Builder/FieldPathTest.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{expression, instance_of};

use crate::builder::support::assert_invalid_argument;

type Factory = fn(&str) -> Result<Value, Thrown>;

fn provide_field_path() -> Vec<(Factory, &'static str)> {
    vec![
        (expression::double_field_path, "ResolvesToDouble"),
        (expression::string_field_path, "ResolvesToString"),
        (expression::object_field_path, "ResolvesToObject"),
        (expression::array_field_path, "ResolvesToArray"),
        (expression::bin_data_field_path, "ResolvesToBinData"),
        (expression::object_id_field_path, "ResolvesToObjectId"),
        (expression::bool_field_path, "ResolvesToBool"),
        (expression::date_field_path, "ResolvesToDate"),
        (expression::null_field_path, "ResolvesToNull"),
        (expression::regex_field_path, "ResolvesToRegex"),
        (expression::javascript_field_path, "ResolvesToJavascript"),
        (expression::int_field_path, "ResolvesToInt"),
        (expression::timestamp_field_path, "ResolvesToTimestamp"),
        (expression::long_field_path, "ResolvesToLong"),
        (expression::decimal_field_path, "ResolvesToDecimal"),
        (expression::number_field_path, "ResolvesToNumber"),
        (expression::field_path, "ResolvesToAny"),
    ]
}

#[test]
fn testFieldPath() -> Result<(), Thrown> {
    for (factory, resolve_class) in provide_field_path() {
        let path = factory("foo")?;
        let name = path.as_object().and_then(|path| path.property(b"name"));
        assert_eq!(name, Some("foo".into()));
        assert!(instance_of(
            &path,
            &format!("MongoDB\\Builder\\Expression\\{resolve_class}")
        ));
        assert!(instance_of(
            &path,
            "MongoDB\\Builder\\Type\\FieldPathInterface"
        ));
    }
    Ok(())
}

#[test]
fn testRejectDollarPrefix() {
    for (factory, _) in provide_field_path() {
        assert_invalid_argument(factory("$foo"), "");
    }
}

#[test]
fn testStringFieldPathAcceptedAsExpression() -> Result<(), Thrown> {
    let operator = expression::abs("$foo")?;
    let value = operator
        .as_object()
        .and_then(|operator| operator.property(b"value"));
    assert_eq!(value, Some("$foo".into()));
    Ok(())
}

#[test]
fn testNonDollarPrefixedStringRejected() {
    assert_invalid_argument(expression::abs("foo"), "");
}
