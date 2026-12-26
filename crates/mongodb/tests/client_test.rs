//! Upstream: mongodb/mongodb tests/ClientTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, error_handler, php_array};
use php2rs_ext_mongodb::driver::{ReadConcern, ReadPreference, WValue, WriteConcern};
use php2rs_mongodb_mongodb::Client;

use crate::support::*;

fn server_uri() -> String {
    uri().unwrap_or_else(|| "mongodb://127.0.0.1:27017".to_owned())
}

fn debug_entry<'a>(debug: &'a PhpArray, name: &str) -> &'a Value {
    debug
        .get(&Key::from(name))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// The read concern, read preference, type map and write concern of a
/// `__debugInfo()`.
#[track_caller]
fn assert_inherited(debug: &PhpArray, read: bool) {
    if read {
        let Value::Object(concern) = debug_entry(debug, "readConcern") else {
            panic!("readConcern")
        };
        assert_eq!(
            Some(ReadConcern::LOCAL),
            concern.downcast_ref::<ReadConcern>().unwrap().level()
        );
        let Value::Object(preference) = debug_entry(debug, "readPreference") else {
            panic!("readPreference")
        };
        assert_eq!(
            ReadPreference::SECONDARY_PREFERRED,
            preference.downcast_ref::<ReadPreference>().unwrap().mode()
        );
    }
    assert_eq!(
        &Value::Array(php_array!["root" => "array"]),
        debug_entry(debug, "typeMap")
    );
    let Value::Object(concern) = debug_entry(debug, "writeConcern") else {
        panic!("writeConcern")
    };
    assert_eq!(
        Some(&WValue::Tag("majority".to_owned())),
        concern.downcast_ref::<WriteConcern>().unwrap().w()
    );
}

fn uri_options() -> PhpArray {
    php_array![
        "readConcernLevel" => ReadConcern::LOCAL,
        "readPreference" => ReadPreference::SECONDARY_PREFERRED,
        "w" => "majority",
    ]
}

fn driver_options() -> PhpArray {
    php_array!["typeMap" => php_array!["root" => "array"]]
}

fn passed_options() -> PhpArray {
    php_array![
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "readPreference" => ReadPreference::new(ReadPreference::SECONDARY_PREFERRED).unwrap().object(),
        "typeMap" => php_array!["root" => "array"],
        "writeConcern" => WriteConcern::new(&Value::from("majority"), None, None).unwrap().object(),
    ]
}

#[test]
fn testConstructorDefaults() {
    let client = Client::new(None, &PhpArray::new(), &PhpArray::new()).unwrap();
    let debug = client.debug_info();
    assert_eq!(
        &Value::from("mongodb://127.0.0.1/"),
        debug_entry(&debug, "uri")
    );
    assert_eq!(
        &Value::Array(php_array![
            "array" => "MongoDB\\Model\\BSONArray",
            "document" => "MongoDB\\Model\\BSONDocument",
            "root" => "MongoDB\\Model\\BSONDocument",
        ]),
        debug_entry(&debug, "typeMap")
    );
    assert_instance_of(
        "MongoDB\\Builder\\BuilderEncoder",
        debug_entry(&debug, "builderEncoder"),
    );
    let Value::Object(concern) = debug_entry(&debug, "writeConcern") else {
        panic!("writeConcern")
    };
    assert!(concern.downcast_ref::<WriteConcern>().unwrap().is_default());
}

#[test]
fn testConstructorDriverOptionTypeChecks() {
    let mut cases = Vec::new();
    for value in invalid_object_values(false) {
        cases.push((php_array!["builderEncoder" => value], INVALID_ARGUMENT));
    }
    for value in invalid_array_values(true) {
        cases.push((php_array!["typeMap" => value], INVALID_ARGUMENT));
    }
    cases.push((
        php_array!["autoEncryption" => php_array!["keyVaultClient" => "foo"]],
        INVALID_ARGUMENT,
    ));
    for name in ["name", "version"] {
        for value in invalid_string_values(false) {
            cases.push((
                php_array!["driver" => php_array![name => value]],
                INVALID_ARGUMENT,
            ));
        }
    }
    for value in invalid_string_values(false) {
        cases.push((
            php_array!["driver" => php_array!["platform" => value]],
            DRIVER_INVALID_ARGUMENT,
        ));
    }
    for (driver_options, class) in cases {
        expect_exception(
            Client::new(Some(&server_uri()), &PhpArray::new(), &driver_options),
            class,
        );
    }
}

#[test]
fn testSelectCollectionInheritsOptions() {
    let client = Client::new(Some(&server_uri()), &uri_options(), &driver_options()).unwrap();
    let collection = client
        .select_collection(
            &database_name(),
            &collection_name("ClientTest"),
            &PhpArray::new(),
        )
        .unwrap();
    assert_inherited(&collection.debug_info(), true);
}

#[test]
fn testSelectCollectionPassesOptions() {
    let client = Client::new(Some(&server_uri()), &PhpArray::new(), &PhpArray::new()).unwrap();
    let collection = client
        .select_collection(
            &database_name(),
            &collection_name("ClientTest"),
            &passed_options(),
        )
        .unwrap();
    assert_inherited(&collection.debug_info(), true);
}

/// `$client->{$databaseName}`: `get_database()`.
#[test]
fn testGetSelectsDatabaseAndInheritsOptions() {
    let client = Client::new(
        Some(&server_uri()),
        &php_array!["w" => "majority"],
        &driver_options(),
    )
    .unwrap();
    let database = client
        .get_database(&database_name(), &PhpArray::new())
        .unwrap();
    let debug = database.debug_info();
    assert_eq!(
        &Value::from(database_name()),
        debug_entry(&debug, "databaseName")
    );
    assert_inherited(&debug, false);
}

#[test]
fn testSelectDatabaseInheritsOptions() {
    let client = Client::new(Some(&server_uri()), &uri_options(), &driver_options()).unwrap();
    let database = client
        .select_database(&database_name(), &PhpArray::new())
        .unwrap();
    assert_inherited(&database.debug_info(), true);
}

#[test]
fn testSelectDatabasePassesOptions() {
    let client = Client::new(Some(&server_uri()), &PhpArray::new(), &PhpArray::new()).unwrap();
    let database = client
        .select_database(&database_name(), &passed_options())
        .unwrap();
    assert_inherited(&database.debug_info(), true);
}

#[test]
fn testToStringIsDeprecated() {
    let client = Client::new(Some(&server_uri()), &PhpArray::new(), &PhpArray::new()).unwrap();
    let (uri, errors) = error_handler::collect(|| client.to_php_string());
    assert_eq!(server_uri(), uri.unwrap());
    assert_eq!(1, errors.len());
}

#[test]
fn testCreateClientEncryptionWithInvalidKeyVaultClient() {
    let client = Client::new(Some(&server_uri()), &PhpArray::new(), &PhpArray::new()).unwrap();
    expect_exception_message(
        client
            .create_client_encryption(&php_array!["keyVaultClient" => "foo"])
            .map(drop),
        INVALID_ARGUMENT,
        "Expected \"keyVaultClient\" option to have type \"MongoDB\\Client\" or \"MongoDB\\Driver\\Manager\" but found \"string\"",
    );
}
