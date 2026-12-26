//! Type maps: how BSON documents and arrays decode into PHP values.
//!
//! Upstream: none

use std::fmt;

use php2rs_compatibility_tools::value::object::is_instance;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, numeric};

use super::registry::{UnserializableFactory, registered_class};
use crate::exception;

/// What a BSON document or array decodes into.
#[derive(Clone)]
pub enum TypeMapEntry {
    /// `'array'`: a PHP array.
    Array,
    /// `'object'` or `'stdClass'`: a `stdClass`.
    Object,
    /// `'bson'`: a `MongoDB\BSON\Document` or `MongoDB\BSON\PackedArray`.
    Bson,
    /// A class implementing `MongoDB\BSON\Unserializable`.
    Class(String, UnserializableFactory),
}

impl fmt::Debug for TypeMapEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Array => f.write_str("Array"),
            Self::Object => f.write_str("Object"),
            Self::Bson => f.write_str("Bson"),
            Self::Class(name, _) => write!(f, "Class({name})"),
        }
    }
}

impl TypeMapEntry {
    /// The entry for a type map value (`'array'`, a class name, ...).
    fn parse(value: &Value) -> Result<Self, Thrown> {
        let name = match value {
            Value::String(name) => name.to_string_lossy().into_owned(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => numeric::float_to_string(*f),
            Value::Bool(true) => "1".to_owned(),
            Value::Bool(false) | Value::Null => String::new(),
            other => other.debug_type(),
        };
        match name.to_ascii_lowercase().as_str() {
            "array" => Ok(Self::Array),
            "object" | "stdclass" => Ok(Self::Object),
            "bson" => Ok(Self::Bson),
            _ => {
                let (class, factory) = registered_class(&name).ok_or_else(|| {
                    exception::invalid_argument(format!("Class {name} does not exist"))
                })?;
                if !is_instance(&*factory(), super::UNSERIALIZABLE) {
                    return Err(exception::invalid_argument(format!(
                        "Class {class} does not implement {}",
                        super::UNSERIALIZABLE
                    )));
                }
                Ok(Self::Class(class, factory))
            }
        }
    }
}

/// A type map (`['root' => ..., 'document' => ..., 'array' => ...,
/// 'fieldPaths' => [...]]`); a missing entry keeps the default.
#[derive(Debug, Clone, Default)]
pub struct TypeMap {
    /// The top-level document. Default: a `stdClass` (or the `__pclass`).
    pub root: Option<TypeMapEntry>,
    /// Embedded documents. Default: a `stdClass` (or the `__pclass`).
    pub document: Option<TypeMapEntry>,
    /// Arrays. Default: a PHP array.
    pub array: Option<TypeMapEntry>,
    /// Entries for dotted field paths; `$` matches any key.
    pub field_paths: Vec<(Vec<String>, TypeMapEntry)>,
}

impl TypeMap {
    /// The type map of a PHP array, validated as the extension does.
    pub fn from_php(type_map: &PhpArray) -> Result<Self, Thrown> {
        let entry = |key: &str| {
            type_map
                .get(&Key::from(key))
                .map(TypeMapEntry::parse)
                .transpose()
        };
        let mut map = Self {
            root: entry("root")?,
            document: entry("document")?,
            array: entry("array")?,
            field_paths: Vec::new(),
        };
        if let Some(paths) = type_map.get(&Key::from("fieldPaths")) {
            let Value::Array(paths) = paths else {
                return Err(exception::invalid_argument(
                    "The 'fieldPaths' element is not an array",
                ));
            };
            for (key, value) in paths {
                let Some(path) = key.as_str() else {
                    return Err(exception::invalid_argument(
                        "The 'fieldPaths' element is not an associative array",
                    ));
                };
                let path = path.to_string_lossy();
                if path.is_empty() {
                    return Err(exception::invalid_argument(
                        "The 'fieldPaths' element may not be an empty string",
                    ));
                }
                if path.starts_with('.') {
                    return Err(exception::invalid_argument(
                        "A 'fieldPaths' key may not start with a '.'",
                    ));
                }
                if path.ends_with('.') {
                    return Err(exception::invalid_argument(
                        "A 'fieldPaths' key may not end with a '.'",
                    ));
                }
                if path.contains("..") {
                    return Err(exception::invalid_argument(
                        "A 'fieldPaths' key may not have an empty segment",
                    ));
                }
                let segments = path.split('.').map(str::to_owned).collect();
                map.field_paths
                    .push((segments, TypeMapEntry::parse(value)?));
            }
        }
        Ok(map)
    }

    /// The type map of an optional PHP value (`null` and a missing value
    /// are the default type map).
    pub fn from_value(type_map: Option<&Value>) -> Result<Self, Thrown> {
        match type_map {
            Some(Value::Array(array)) => Self::from_php(array),
            _ => Ok(Self::default()),
        }
    }

    /// `['root' => 'bson']`.
    pub const fn bson() -> Self {
        Self {
            root: Some(TypeMapEntry::Bson),
            document: None,
            array: None,
            field_paths: Vec::new(),
        }
    }

    /// `['root' => 'array', 'document' => 'array', 'array' => 'array']`.
    pub const fn all_arrays() -> Self {
        Self {
            root: Some(TypeMapEntry::Array),
            document: Some(TypeMapEntry::Array),
            array: Some(TypeMapEntry::Array),
            field_paths: Vec::new(),
        }
    }

    /// The field path entry for `path`, if one matches.
    pub(crate) fn field_path(&self, path: &[String]) -> Option<&TypeMapEntry> {
        self.field_paths
            .iter()
            .find(|(segments, _)| {
                segments.len() == path.len()
                    && segments
                        .iter()
                        .zip(path)
                        .all(|(segment, key)| segment == "$" || segment == key)
            })
            .map(|(_, entry)| entry)
    }
}
