//! Upstream: mongodb/mongodb tests/Model/AutoEncryptionOptionsTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::model::AutoEncryptionOptions;

use crate::support::*;

/// `fromArrayProvider()`. `keyVaultClient` takes the manager of a client.
#[test]
fn testFromArray() {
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
fn testFromArrayFailsForInvalidOptions() {
    expect_exception(
        AutoEncryptionOptions::from_array(&php_array!["keyVaultClient" => std_class()]),
        INVALID_ARGUMENT,
    );
}
