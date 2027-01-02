//! `MongoDB\Model\DriverOptions`: the checked driver options of a client.
//!
//! Upstream: mongodb/mongodb src/Model/DriverOptions.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::AutoEncryptionOptions;
use crate::exception;
use crate::functions::option;
use crate::operation::Check;
use crate::settings::{default_builder_encoder, default_type_map};

/// The version of the PHP library that this crate ports.
const VERSION: &str = "2.6.0";

/// `MongoDB\Model\DriverOptions`: the checked driver options of a client.
#[derive(Debug, Clone)]
pub struct DriverOptions {
    type_map: PhpArray,
    builder_encoder: Value,
    auto_encryption: Option<PhpArray>,
    driver: PhpArray,
    misc_options: PhpArray,
}

/// The option `name`, which is an array or `null`.
fn array_option(options: &PhpArray, name: &str) -> Result<PhpArray, Thrown> {
    match option(options, name) {
        None => Ok(PhpArray::new()),
        Some(Value::Array(value)) => Ok(value.clone()),
        Some(other) => Err(invalid_array(name, other)),
    }
}

fn invalid_array(name: &str, value: &Value) -> Thrown {
    exception::invalid_type(&format!("\"{name}\" driver option"), value, &["array"])
}

impl DriverOptions {
    /// `DriverOptions::fromArray($options)`.
    pub fn from_array(options: &PhpArray) -> Result<Self, Thrown> {
        let type_map = match options.get(&Key::from("typeMap")) {
            None => default_type_map(),
            Some(Value::Array(type_map)) => type_map.clone(),
            Some(other) => return Err(invalid_array("typeMap", other)),
        };
        Check(options).builder_encoder()?;
        let auto_encryption = array_option(options, "autoEncryption")?;
        let driver = array_option(options, "driver")?;
        let auto_encryption = if auto_encryption.is_empty() {
            None
        } else {
            Some(AutoEncryptionOptions::from_array(&auto_encryption)?.to_array())
        };
        let mut misc_options = options.clone();
        for name in ["typeMap", "builderEncoder", "autoEncryption", "driver"] {
            misc_options.remove(&Key::from(name));
        }
        let mut result = Self {
            type_map,
            builder_encoder: option(options, "builderEncoder")
                .cloned()
                .unwrap_or_else(default_builder_encoder),
            auto_encryption,
            driver: PhpArray::new(),
            misc_options,
        };
        result.driver = result.merge_driver_info(&driver)?;
        Ok(result)
    }

    /// `$typeMap`.
    pub const fn type_map(&self) -> &PhpArray {
        &self.type_map
    }

    /// `$builderEncoder`.
    pub const fn builder_encoder(&self) -> &Value {
        &self.builder_encoder
    }

    /// `$autoEncryption`.
    pub const fn auto_encryption(&self) -> Option<&PhpArray> {
        self.auto_encryption.as_ref()
    }

    /// `$driver`: the names, versions and platform for the handshake.
    pub const fn driver(&self) -> &PhpArray {
        &self.driver
    }

    /// `isAutoEncryptionEnabled()`.
    pub fn is_auto_encryption_enabled(&self) -> bool {
        self.auto_encryption
            .as_ref()
            .is_some_and(|options| option(options, "keyVaultNamespace").is_some())
    }

    /// `toArray()`.
    pub fn to_array(&self) -> PhpArray {
        let mut options = PhpArray::from_iter([
            ("typeMap", Value::Array(self.type_map.clone())),
            ("builderEncoder", self.builder_encoder.clone()),
        ]);
        if let Some(auto_encryption) = &self.auto_encryption {
            options.insert("autoEncryption", Value::Array(auto_encryption.clone()));
        }
        options.insert("driver", Value::Array(self.driver.clone()));
        for (key, value) in &self.misc_options {
            if !value.is_null() {
                options.insert(key.clone(), value.clone());
            }
        }
        options
    }

    /// `mergeDriverInfo()`: the library's name and version, then the
    /// application's.
    fn merge_driver_info(&self, driver: &PhpArray) -> Result<PhpArray, Thrown> {
        let string = |name: &str| match option(driver, name) {
            None => Ok(None),
            Some(Value::String(value)) => Ok(Some(value.to_string_lossy().into_owned())),
            Some(other) => Err(exception::invalid_type(
                &format!("\"{name}\" handshake option"),
                other,
                &["string"],
            )),
        };
        let (name, version) = (string("name")?, string("version")?);
        let mut platform = string("platform")?;
        if self.is_auto_encryption_enabled() {
            let given = platform.unwrap_or_default();
            platform = Some(format!("iue {given}").trim().to_owned());
        }
        let with = |own: &str, given: Option<String>| {
            Value::from(given.map_or_else(|| own.to_owned(), |given| format!("{own}/{given}")))
        };
        let mut merged = PhpArray::from_iter([
            ("name", with("PHPLIB", name)),
            ("version", with(VERSION, version)),
        ]);
        if let Some(platform) = platform {
            merged.insert("platform", Value::from(platform));
        }
        Ok(merged)
    }
}
