//! `MongoDB\Model\SearchIndexInput`: a search index specification for
//! `createSearchIndexes`.
//!
//! Upstream: mongodb/mongodb src/Model/SearchIndexInput.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson;

use crate::exception;
use crate::functions::{is_document, option};

/// `MongoDB\Model\SearchIndexInput`: a search index specification for
/// `createSearchIndexes`.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchIndexInput {
    index: PhpArray,
}

impl SearchIndexInput {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\SearchIndexInput";

    /// `new SearchIndexInput($index)`: `definition` is required; `name`
    /// and `type` are strings.
    pub fn new(index: PhpArray) -> Result<Self, Thrown> {
        let definition = option(&index, "definition").ok_or_else(|| {
            exception::invalid_argument(
                "Required \"definition\" document is missing from search index specification",
            )
        })?;
        if !is_document(definition) {
            return Err(exception::expected_document_type(
                "\"definition\" option",
                definition,
            ));
        }
        for name in ["name", "type"] {
            if let Some(value) = option(&index, name)
                && !matches!(value, Value::String(_))
            {
                return Err(exception::invalid_type(
                    &format!("\"{name}\" option"),
                    value,
                    &["string"],
                ));
            }
        }
        Ok(Self { index })
    }

    /// `bsonSerialize()`.
    pub fn bson_serialize(&self) -> Value {
        StdClass::object(self.index.clone())
    }

    /// The index input as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for SearchIndexInput {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [bson::SERIALIZABLE, bson::TYPE]
            .iter()
            .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        name.eq_ignore_ascii_case("bsonSerialize")
            .then(|| Ok(self.bson_serialize()))
    }
}
