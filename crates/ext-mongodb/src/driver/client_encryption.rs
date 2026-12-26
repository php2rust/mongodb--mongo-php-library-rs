//! `MongoDB\Driver\ClientEncryption`: the part that the MongoDB library
//! uses. This port has no implementation, because encryption needs
//! libmongocrypt.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

/// `MongoDB\Driver\ClientEncryption`.
pub trait ClientEncryption {
    /// `createDataKey($kmsProvider, $options)`: the id of a new data key.
    fn create_data_key(&self, kms_provider: &str, options: &PhpArray) -> Result<Value, Thrown>;
}
