//! `MongoDB\Model\DatabaseInfo`: a database's entry of `listDatabases`.
//!
//! Upstream: mongodb/mongodb src/Model/DatabaseInfo.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

use super::{Info, info_object, to_int, to_string};

/// `MongoDB\Model\DatabaseInfo`: a database's entry of `listDatabases`.
#[derive(Debug, Clone, PartialEq)]
pub struct DatabaseInfo(Info);

impl DatabaseInfo {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\DatabaseInfo";

    /// `new DatabaseInfo($info)`.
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

    /// `getName()`.
    pub fn name(&self) -> String {
        to_string(self.0.get("name"))
    }

    /// `getSizeOnDisk()`.
    pub fn size_on_disk(&self) -> i64 {
        to_int(self.0.get("sizeOnDisk"))
    }

    /// `isEmpty()`.
    pub fn is_empty(&self) -> bool {
        self.0.truthy("empty")
    }

    /// The info as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

info_object!(DatabaseInfo, [], {
    "getname" => |this| Value::from(this.name()),
    "getsizeondisk" => |this| Value::Int(this.size_on_disk()),
    "isempty" => |this| Value::Bool(this.is_empty()),
});
