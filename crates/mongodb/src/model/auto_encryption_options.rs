//! `MongoDB\Model\AutoEncryptionOptions`: the options of automatic and
//! explicit encryption.
//!
//! Upstream: mongodb/mongodb src/Model/AutoEncryptionOptions.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::Manager;

use crate::exception;

/// `MongoDB\Model\AutoEncryptionOptions`: the options of automatic and explicit
/// encryption.
#[derive(Debug, Clone)]
pub struct AutoEncryptionOptions(PhpArray);

impl AutoEncryptionOptions {
    /// `AutoEncryptionOptions::fromArray($options)`: `keyVaultClient` is a
    /// [`Manager`], for example the one of a [`Client`](crate::Client).
    pub fn from_array(options: &PhpArray) -> Result<Self, Thrown> {
        let mut misc_options = options.clone();
        let mut kms_providers = misc_options
            .remove(&Key::from("kmsProviders"))
            .unwrap_or_default();
        let key_vault_client = misc_options
            .remove(&Key::from("keyVaultClient"))
            .unwrap_or_default();
        // The server requires an empty document for automatic credentials.
        if let Value::Array(providers) = &mut kms_providers {
            for (name, provider) in &providers.clone() {
                if matches!(provider, Value::Array(provider) if provider.is_empty()) {
                    providers.insert(name.clone(), StdClass::object(PhpArray::new()));
                }
            }
        }
        let is_manager = |value: &Value| {
            value
                .as_object()
                .is_some_and(|object| object.downcast_ref::<Manager>().is_some())
        };
        if !key_vault_client.is_null() && !is_manager(&key_vault_client) {
            return Err(exception::invalid_type(
                "\"keyVaultClient\" option",
                &key_vault_client,
                &["MongoDB\\Client", Manager::CLASS],
            ));
        }
        let mut result = PhpArray::from_iter([
            ("keyVaultClient", key_vault_client),
            ("kmsProviders", kms_providers),
        ]);
        for (key, value) in &misc_options {
            result.insert(key.clone(), value.clone());
        }
        Ok(Self(
            result
                .iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        ))
    }

    /// `toArray()`.
    pub fn to_array(&self) -> PhpArray {
        self.0.clone()
    }
}
