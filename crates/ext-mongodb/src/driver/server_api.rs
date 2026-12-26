//! `MongoDB\Driver\ServerApi`.
//!
//! Upstream: none

use mongodb::options::{ServerApi as DriverServerApi, ServerApiVersion};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::exception;

/// `MongoDB\Driver\ServerApi`: the version of the server API that a client
/// declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServerApi {
    strict: Option<bool>,
    deprecation_errors: Option<bool>,
}

impl ServerApi {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\ServerApi";
    /// `ServerApi::V1`.
    pub const V1: &'static str = "1";

    /// `new ServerApi($version, $strict, $deprecationErrors)`.
    pub fn new(
        version: &str,
        strict: Option<bool>,
        deprecation_errors: Option<bool>,
    ) -> Result<Self, Thrown> {
        if version == Self::V1 {
            Ok(Self {
                strict,
                deprecation_errors,
            })
        } else {
            Err(exception::invalid_argument(format!(
                "Server API version \"{version}\" is not supported in this driver version"
            )))
        }
    }

    /// The option of the driver.
    pub(crate) fn to_driver(self) -> DriverServerApi {
        let mut api = DriverServerApi::builder()
            .version(ServerApiVersion::V1)
            .build();
        api.strict = self.strict;
        api.deprecation_errors = self.deprecation_errors;
        api
    }

    /// `bsonSerialize()`: the version, and the values that were given.
    pub fn bson_serialize(self) -> PhpArray {
        self.properties()
            .iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect()
    }

    /// The server API as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for ServerApi {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn instance_of(&self, class: &str) -> bool {
        class
            .trim_start_matches('\\')
            .eq_ignore_ascii_case("MongoDB\\BSON\\Serializable")
    }

    fn properties(&self) -> PhpArray {
        let flag = |value: Option<bool>| value.map_or(Value::Null, Value::Bool);
        PhpArray::from_iter([
            ("version", Value::from(Self::V1)),
            ("strict", flag(self.strict)),
            ("deprecationErrors", flag(self.deprecation_errors)),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        name.eq_ignore_ascii_case("bsonSerialize")
            .then(|| Ok(StdClass::object(self.bson_serialize())))
    }
}
