//! The BSON classes (`MongoDB\BSON\*`), the encoding of PHP values into
//! BSON and the type maps that decode BSON into PHP values.
//!
//! Upstream: none

mod binary;
mod decode;
mod document;
mod encode;
mod json;
mod json_date;
mod json_number;
mod json_reader;
mod object_id;
mod registry;
mod scalars;
mod type_map;
mod utc_date_time;
mod vector;

pub use binary::Binary;
pub(crate) use decode::{to_php, to_php_value};
pub use document::{Document, PackedArray};
pub(crate) use encode::{from_php, from_php_value};
pub use object_id::ObjectId;
pub use registry::{UnserializableFactory, register_class, registered_class};
pub use scalars::{
    DbPointer, Decimal128, Int64, Javascript, MaxKey, MinKey, Regex, Symbol, Timestamp, Undefined,
};
pub use type_map::{TypeMap, TypeMapEntry};
pub use utc_date_time::UtcDateTime;
pub use vector::VectorType;

/// `MongoDB\BSON\Type`, the interface of every BSON class.
pub const TYPE: &str = "MongoDB\\BSON\\Type";
/// `MongoDB\BSON\Serializable`: `bsonSerialize()` gives the document.
pub const SERIALIZABLE: &str = "MongoDB\\BSON\\Serializable";
/// `MongoDB\BSON\Unserializable`: `bsonUnserialize()` takes the document.
pub const UNSERIALIZABLE: &str = "MongoDB\\BSON\\Unserializable";
/// `MongoDB\BSON\Persistable`: both, with the class kept in `__pclass`.
pub const PERSISTABLE: &str = "MongoDB\\BSON\\Persistable";

/// `instanceof` for the BSON classes, which implement `Type`,
/// `JsonSerializable` and `Stringable` besides their own interface.
pub(crate) fn instance_of(own_interface: Option<&str>, class: &str) -> bool {
    let class = class.trim_start_matches('\\');
    class.eq_ignore_ascii_case(TYPE)
        || class.eq_ignore_ascii_case("JsonSerializable")
        || own_interface.is_some_and(|interface| class.eq_ignore_ascii_case(interface))
}
