//! `MongoDB\Model\CollectionInfo`: a collection's entry of
//! `listCollections`.
//!
//! Upstream: mongodb/mongodb src/Model/CollectionInfo.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{Info, info_object, to_array, to_int, to_string};

/// `MongoDB\Model\CollectionInfo`: a collection's entry of `listCollections`.
#[derive(Debug, Clone, PartialEq)]
pub struct CollectionInfo(Info);

impl CollectionInfo {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\CollectionInfo";

    /// `new CollectionInfo($info)`.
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

    /// The entry `options.<name>`, if `options` is an array or object.
    fn option(&self, name: &str) -> Option<Value> {
        match self.0.get("options")? {
            Value::Array(options) => options.get(&Key::from(name)).cloned(),
            Value::Object(options) => options.property(name.as_bytes()),
            _ => None,
        }
    }

    /// `getCappedMax()`.
    pub fn capped_max(&self) -> Option<i64> {
        self.option("max")
            .filter(|max| !max.is_null())
            .map(|max| to_int(Some(&max)))
    }

    /// `getCappedSize()`.
    pub fn capped_size(&self) -> Option<i64> {
        self.option("size")
            .filter(|size| !size.is_null())
            .map(|size| to_int(Some(&size)))
    }

    /// `getIdIndex()`.
    pub fn id_index(&self) -> PhpArray {
        to_array(self.0.get("idIndex"))
    }

    /// `getInfo()`.
    pub fn info(&self) -> PhpArray {
        to_array(self.0.get("info"))
    }

    /// `getName()`.
    pub fn name(&self) -> String {
        to_string(self.0.get("name"))
    }

    /// `getOptions()`.
    pub fn options(&self) -> PhpArray {
        to_array(self.0.get("options"))
    }

    /// `getType()`.
    pub fn collection_type(&self) -> String {
        to_string(self.0.get("type"))
    }

    /// `isCapped()`.
    pub fn is_capped(&self) -> bool {
        self.option("capped")
            .is_some_and(|capped| capped.is_truthy())
    }

    /// `isView()`.
    pub fn is_view(&self) -> bool {
        self.collection_type() == "view"
    }

    /// The info as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

info_object!(CollectionInfo, [], {
    "getcappedmax" => |this| this.capped_max().map_or(Value::Null, Value::Int),
    "getcappedsize" => |this| this.capped_size().map_or(Value::Null, Value::Int),
    "getidindex" => |this| Value::Array(this.id_index()),
    "getinfo" => |this| Value::Array(this.info()),
    "getname" => |this| Value::from(this.name()),
    "getoptions" => |this| Value::Array(this.options()),
    "gettype" => |this| Value::from(this.collection_type()),
    "iscapped" => |this| Value::Bool(this.is_capped()),
    "isview" => |this| Value::Bool(this.is_view()),
});
