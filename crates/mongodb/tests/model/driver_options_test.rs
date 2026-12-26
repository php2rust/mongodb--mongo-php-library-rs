//! Upstream: mongodb/mongodb tests/Model/DriverOptionsTest.php tests/Model/AutoEncryptionOptionsTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::model::{AutoEncryptionOptions, DriverOptions};

use crate::support::*;

/// `provideOptions()`: the options, and `toArray()` without the driver
/// version and the encoder.
#[test]
fn testFromArray() {
    let defaults = DriverOptions::from_array(&PhpArray::new()).unwrap();
    let type_map = php_array![
        "array" => "MongoDB\\Model\\BSONArray",
        "document" => "MongoDB\\Model\\BSONDocument",
        "root" => "MongoDB\\Model\\BSONDocument",
    ];
    for (options, type_map, expected) in [
        // defaults
        (
            PhpArray::new(),
            type_map.clone(),
            "{'driver': {'name': 'PHPLIB'}}",
        ),
        // encryption enabled
        (
            ja("{'autoEncryption': {'keyVaultNamespace': 'foo'}}"),
            type_map.clone(),
            "{'autoEncryption': {'keyVaultNamespace': 'foo'}, 'driver': {'name': 'PHPLIB', 'platform': 'iue'}}",
        ),
        // encryption enabled with platform
        (
            ja("{'autoEncryption': {'keyVaultNamespace': 'foo'}, 'driver': {'platform': 'bar'}}"),
            type_map,
            "{'autoEncryption': {'keyVaultNamespace': 'foo'}, 'driver': {'name': 'PHPLIB', 'platform': 'iue bar'}}",
        ),
        // extra options
        (
            with(
                &ja(
                    "{'typeMap': [], 'autoEncryption': [], 'some': 'option', 'some_other': {'option': 'too'}, 'driver': {'platform': 'foo'}}",
                ),
                "builderEncoder",
                defaults.builder_encoder().clone(),
            ),
            PhpArray::new(),
            "{'driver': {'name': 'PHPLIB', 'platform': 'foo'}, 'some': 'option', 'some_other': {'option': 'too'}}",
        ),
    ] {
        let mut actual = DriverOptions::from_array(&options).unwrap().to_array();
        let encoder = actual.remove(&Key::from("builderEncoder")).unwrap();
        assert_instance_of("MongoDB\\Builder\\BuilderEncoder", &encoder);
        let Some(Value::Array(mut driver)) = actual.get(&Key::from("driver")).cloned() else {
            panic!("no driver")
        };
        driver.remove(&Key::from("version")).unwrap();
        actual.insert("driver", Value::Array(driver));
        assert_equals(
            &Value::Array(with(&ja(expected), "typeMap", Value::Array(type_map))),
            &Value::Array(actual),
        );
    }
}

/// `provideInvalidOptions()`.
#[test]
fn testFromArrayFailsForInvalidOptions() {
    for options in [
        ja("{'typeMap': null}"),
        php_array!["builderEncoder" => std_class()],
        ja("{'autoEncryption': true}"),
        ja("{'driver': 'foo'}"),
        ja("{'driver': {'name': 1}}"),
        ja("{'driver': {'version': 1}}"),
        ja("{'driver': {'platform': 5}}"),
    ] {
        expect_exception(DriverOptions::from_array(&options), INVALID_ARGUMENT);
    }
}

#[test]
fn testIsAutoEncryptionEnabled() {
    let providers = jv("{'foo': '?0', 'aws': {'foo': 'bar'}}", &[std_class()]);
    let enabled = php_array![
        "kmsProviders" => providers.clone(),
        "autoEncryption" => j("{'keyVaultNamespace': 'foo'}"),
    ];
    assert!(
        DriverOptions::from_array(&enabled)
            .unwrap()
            .is_auto_encryption_enabled()
    );
    let not_enabled = php_array!["autoEncryption" => php_array!["kmsProviders" => providers]];
    assert!(
        !DriverOptions::from_array(&not_enabled)
            .unwrap()
            .is_auto_encryption_enabled()
    );
}

/// `provideDriverInfo()`.
#[test]
fn testDriverInfo() {
    let info = |options: &str| {
        let options = php_array!["driver" => j(options)];
        let options = DriverOptions::from_array(&options).unwrap();
        let text = |name: &str| {
            options
                .driver()
                .get(&Key::from(name))
                .and_then(Value::as_string)
                .map(|text| text.to_string_lossy().into_owned())
        };
        (
            text("name").unwrap(),
            text("version").unwrap(),
            text("platform"),
        )
    };
    let (name, version, platform) = info("{'name': 'foo', 'version': 'bar', 'platform': 'baz'}");
    assert_eq!("PHPLIB/foo", name);
    assert!(version.len() > "/bar".len() && version.ends_with("/bar"));
    assert_eq!(Some("baz"), platform.as_deref());

    let (name, version, platform) = info("[]");
    assert_eq!("PHPLIB", name);
    assert!(!version.is_empty());
    assert_eq!(None, platform);
}

/// `fromArrayProvider()`. `keyVaultClient` takes the manager of a client.
#[test]
fn testAutoEncryptionOptionsFromArray() {
    let client = Client::new(None, &PhpArray::new(), &PhpArray::new()).unwrap();
    let manager = client.manager().clone().object();
    let with_manager = php_array!["keyVaultClient" => manager, "kmsProviders" => std_class()];
    let extra = |foo: Value| {
        jav(
            "{'kmsProviders': {'foo': '?0', 'aws': {'foo': 'bar'}}, 'tlsProviders': [{'foo': 'bar'}], 'disableClientPersistence': false}",
            &[foo],
        )
    };
    for (options, expected) in [
        (with_manager.clone(), with_manager),
        (extra(Value::Array(PhpArray::new())), extra(std_class())),
    ] {
        let actual = AutoEncryptionOptions::from_array(&options)
            .unwrap()
            .to_array();
        assert_equals(&Value::Array(expected), &Value::Array(actual));
    }
}

#[test]
fn testAutoEncryptionOptionsFromArrayFailsForInvalidOptions() {
    expect_exception(
        AutoEncryptionOptions::from_array(&php_array!["keyVaultClient" => std_class()]),
        INVALID_ARGUMENT,
    );
}
