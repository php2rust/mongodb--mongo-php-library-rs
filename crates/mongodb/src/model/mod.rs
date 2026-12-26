//! The model classes (`MongoDB\Model\*`): the documents and arrays the
//! default type map decodes into, and the results of the `list*`
//! operations.
//!
//! Upstream: none

use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

mod array_object;
mod auto_encryption_options;
mod bson_array;
mod bson_document;
mod bson_iterator;
mod caching_iterator;
mod callback_iterator;
pub(crate) mod change_stream_iterator;
mod codec_cursor;
mod collection_info;
mod database_info;
mod driver_options;
mod index_info;
mod index_input;
mod search_index_input;

pub use array_object::{ARRAY_AS_PROPS, STD_PROP_LIST};
pub use auto_encryption_options::AutoEncryptionOptions;
pub use bson_array::BsonArray;
pub use bson_document::BsonDocument;
pub use bson_iterator::BsonIterator;
pub use caching_iterator::CachingIterator;
pub use callback_iterator::CallbackIterator;
pub use change_stream_iterator::ChangeStreamIterator;
pub use codec_cursor::{CodecCursor, Documents, ResultCursor};
pub use collection_info::CollectionInfo;
pub use database_info::DatabaseInfo;
pub use driver_options::DriverOptions;
pub use index_info::IndexInfo;
pub use index_input::IndexInput;
use php2rs_compatibility_tools::value::{object, ops, value};
use php2rs_ext_mongodb::bson;
pub use search_index_input::SearchIndexInput;

use crate::exception;

/// Registers `BSONDocument` and `BSONArray` for type maps (the default
/// type map of a `Client` names them).
pub fn register_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        #[expect(clippy::disallowed_types, reason = "the registry's factory type")]
        bson::register_class(
            BsonDocument::CLASS,
            Arc::new(|| value::new_object(BsonDocument::default())),
        );
        #[expect(clippy::disallowed_types, reason = "the registry's factory type")]
        bson::register_class(
            BsonArray::CLASS,
            Arc::new(|| value::new_object(BsonArray::default())),
        );
    });
}

/// The `ArrayAccess` of the immutable info classes: `$info[$offset]`
/// reads, `isset()` uses `array_key_exists()`, and writes throw.
#[derive(Debug, Clone, PartialEq)]
struct Info {
    class: &'static str,
    info: PhpArray,
}

impl Info {
    /// `$this->info[$offset]`: `null` for a missing key (PHP warns).
    fn get(&self, offset: &str) -> Option<&Value> {
        self.info.get(&Key::from(offset))
    }

    /// `! empty($this->info[$offset])`.
    fn truthy(&self, offset: &str) -> bool {
        self.get(offset).is_some_and(Value::is_truthy)
    }

    fn offset_get(&self, offset: &Value) -> Value {
        Key::from_value(offset)
            .and_then(|key| self.info.get(&key).cloned())
            .unwrap_or_default()
    }

    fn offset_exists(&self, offset: &Value) -> bool {
        Key::from_value(offset).is_some_and(|key| self.info.get(&key).is_some())
    }

    fn immutable(&self) -> Thrown {
        exception::class_is_immutable(self.class)
    }
}

/// `(array) $value`, for an info entry.
fn to_array(value: Option<&Value>) -> PhpArray {
    object::to_array(value.unwrap_or(&Value::Null))
}

/// `(int) $value`.
fn to_int(value: Option<&Value>) -> i64 {
    ops::to_int(value.unwrap_or(&Value::Null))
}

/// `(string) $value`.
fn to_string(value: Option<&Value>) -> String {
    ops::to_string(value.unwrap_or(&Value::Null))
        .map_or_default(|text| text.to_string_lossy().into_owned())
}

/// Implements `PhpObject` for an info class: `__debugInfo()`, the
/// `ArrayAccess` methods, and `extra` methods (`"name" => |this| value`).
macro_rules! info_object {
    ($type:ty, [$($interface:literal),*], { $($method:literal => $body:expr),* $(,)? }) => {
        impl php2rs_compatibility_tools::value::PhpObject for $type {
            fn class(&self) -> &str {
                Self::CLASS
            }

            fn properties(&self) -> php2rs_compatibility_tools::value::PhpArray {
                php2rs_compatibility_tools::value::PhpArray::new()
            }

            fn instance_of(&self, class: &str) -> bool {
                ["ArrayAccess" $(, $interface)*]
                    .iter()
                    .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
            }

            fn offset_get(&self, offset: &php2rs_compatibility_tools::value::Value) -> Option<Result<php2rs_compatibility_tools::value::Value, php2rs_compatibility_tools::value::Thrown>> {
                Some(Ok(self.0.offset_get(offset)))
            }

            fn offset_exists(&self, offset: &php2rs_compatibility_tools::value::Value) -> Option<Result<bool, php2rs_compatibility_tools::value::Thrown>> {
                Some(Ok(self.0.offset_exists(offset)))
            }

            fn offset_set(&self, _offset: Option<&php2rs_compatibility_tools::value::Value>, _value: php2rs_compatibility_tools::value::Value) -> Option<Result<(), php2rs_compatibility_tools::value::Thrown>> {
                Some(Err(self.0.immutable()))
            }

            fn offset_unset(&self, _offset: &php2rs_compatibility_tools::value::Value) -> Option<Result<(), php2rs_compatibility_tools::value::Thrown>> {
                Some(Err(self.0.immutable()))
            }

            fn call_method(&self, name: &str, arguments: &[php2rs_compatibility_tools::value::Value]) -> Option<Result<php2rs_compatibility_tools::value::Value, php2rs_compatibility_tools::value::Thrown>> {
                let first = arguments.first().unwrap_or(&php2rs_compatibility_tools::value::Value::Null);
                let call: fn(&Self) -> php2rs_compatibility_tools::value::Value = match name.to_ascii_lowercase().as_str() {
                    "__debuginfo" => |this| php2rs_compatibility_tools::value::Value::Array(this.debug_info()),
                    "offsetget" => return Some(Ok(self.0.offset_get(first))),
                    "offsetexists" => return Some(Ok(php2rs_compatibility_tools::value::Value::Bool(self.0.offset_exists(first)))),
                    "offsetset" | "offsetunset" => return Some(Err(self.0.immutable())),
                    $($method => $body,)*
                    _ => return None,
                };
                Some(Ok(call(self)))
            }
        }
    };
}

pub(crate) use info_object;
