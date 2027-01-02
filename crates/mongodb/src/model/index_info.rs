//! `MongoDB\Model\IndexInfo`: an index's entry of `listIndexes`.
//!
//! Upstream: mongodb/mongodb src/Model/IndexInfo.php

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Value};

use super::{Info, info_object, to_array, to_int, to_string};

/// `MongoDB\Model\IndexInfo`: an index's entry of `listIndexes`.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexInfo(Info);

impl IndexInfo {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\IndexInfo";

    /// `new IndexInfo($info)`.
    pub const fn new(info: PhpArray) -> Self {
        Self(Info {
            class: Self::CLASS,
            info,
        })
    }

    /// `__debugInfo()`.
    pub fn debug_info(&self) -> PhpArray {
        self.0.info.clone()
    }

    /// `getKey()`.
    pub fn key(&self) -> PhpArray {
        to_array(self.0.get("key"))
    }

    /// `getName()`, also `__toString()`.
    pub fn name(&self) -> String {
        to_string(self.0.get("name"))
    }

    /// `getVersion()`.
    pub fn version(&self) -> i64 {
        to_int(self.0.get("v"))
    }

    /// `in_array($type, $this->getKey(), true)`.
    fn has_key_type(&self, index_type: &str) -> bool {
        let index_type = Value::from(index_type);
        self.key()
            .values()
            .any(|value| value.identical(&index_type))
    }

    /// `is2dSphere()`.
    pub fn is_2d_sphere(&self) -> bool {
        self.has_key_type("2dsphere")
    }

    /// `isSparse()`.
    pub fn is_sparse(&self) -> bool {
        self.0.truthy("sparse")
    }

    /// `isText()`.
    pub fn is_text(&self) -> bool {
        self.has_key_type("text")
    }

    /// `isTtl()`.
    pub fn is_ttl(&self) -> bool {
        self.0.get("expireAfterSeconds").is_some()
    }

    /// `isUnique()`.
    pub fn is_unique(&self) -> bool {
        self.0.truthy("unique")
    }

    /// The info as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

info_object!(IndexInfo, ["Stringable"], {
    "__tostring" => |this| Value::from(this.name()),
    "getkey" => |this| Value::Array(this.key()),
    "getname" => |this| Value::from(this.name()),
    "getversion" => |this| Value::Int(this.version()),
    "is2dsphere" => |this| Value::Bool(this.is_2d_sphere()),
    "issparse" => |this| Value::Bool(this.is_sparse()),
    "istext" => |this| Value::Bool(this.is_text()),
    "isttl" => |this| Value::Bool(this.is_ttl()),
    "isunique" => |this| Value::Bool(this.is_unique()),
});

impl IndexInfo {
    /// `(string) $info`.
    pub fn to_php_string(&self) -> PhpString {
        PhpString::from(self.name())
    }
}
