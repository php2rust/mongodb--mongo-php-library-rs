//! The `ArrayObject` behaviour `BSONDocument` and `BSONArray` extend: an
//! array kept in the object, read and changed through `ArrayAccess`, and
//! (with `ARRAY_AS_PROPS`) as properties.
//!
//! Upstream: none

use std::sync::RwLock;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, object};

/// `ArrayObject::STD_PROP_LIST`.
pub const STD_PROP_LIST: i64 = 1;
/// `ArrayObject::ARRAY_AS_PROPS`.
pub const ARRAY_AS_PROPS: i64 = 2;

/// The interfaces an `ArrayObject` implements.
const INTERFACES: [&str; 6] = [
    "ArrayObject",
    "IteratorAggregate",
    "Traversable",
    "ArrayAccess",
    "Serializable",
    "Countable",
];

/// An `ArrayObject`'s storage and flags.
#[derive(Debug, Default)]
pub struct ArrayStorage {
    array: RwLock<PhpArray>,
    flags: RwLock<i64>,
}

impl ArrayStorage {
    /// `new ArrayObject($array, $flags)`.
    pub const fn new(array: PhpArray, flags: i64) -> Self {
        Self {
            array: RwLock::new(array),
            flags: RwLock::new(flags),
        }
    }

    /// `getArrayCopy()`.
    pub fn get(&self) -> PhpArray {
        self.array.read().map_or_default(|array| array.clone())
    }

    /// `exchangeArray($array)`.
    pub fn exchange(&self, array: PhpArray) {
        if let Ok(mut storage) = self.array.write() {
            *storage = array;
        }
    }

    /// `getFlags()`.
    pub fn flags(&self) -> i64 {
        self.flags.read().map_or(0, |flags| *flags)
    }

    /// `setFlags($flags)`.
    pub fn set_flags(&self, flags: i64) {
        if let Ok(mut storage) = self.flags.write() {
            *storage = flags;
        }
    }

    /// `$object[$offset]`: `null` for a missing entry (PHP warns).
    pub fn offset_get(&self, offset: &Value) -> Value {
        Key::from_value(offset)
            .and_then(|key| self.get().get(&key).cloned())
            .unwrap_or_default()
    }

    /// `isset($object[$offset])`.
    pub fn offset_isset(&self, offset: &Value) -> bool {
        Key::from_value(offset)
            .and_then(|key| self.get().get(&key).cloned())
            .is_some_and(|value| !value.is_null())
    }

    /// `$object[$offset] = $value`, or `$object[] = $value`.
    pub fn offset_set(&self, offset: Option<&Value>, value: Value) -> Result<(), Thrown> {
        let Ok(mut array) = self.array.write() else {
            return Ok(());
        };
        match offset.filter(|offset| !offset.is_null()) {
            Some(offset) => {
                let key = Key::from_value(offset)
                    .ok_or_else(|| Thrown::new("TypeError", "Illegal offset type", 0))?;
                array.insert(key, value);
            }
            None => {
                if array.push(value).is_err() {
                    return Err(Thrown::new(
                        "Error",
                        "Cannot add element to the array as the next element is already occupied",
                        0,
                    ));
                }
            }
        }
        Ok(())
    }

    /// `unset($object[$offset])`.
    pub fn offset_unset(&self, offset: &Value) {
        if let Some(key) = Key::from_value(offset)
            && let Ok(mut array) = self.array.write()
        {
            array.remove(&key);
        }
    }

    /// `$object->$name` with `ARRAY_AS_PROPS`.
    pub fn property(&self, name: &[u8]) -> Option<Value> {
        if self.flags() & ARRAY_AS_PROPS == 0 {
            return None;
        }
        self.get().get(&Key::from_bytes(name)).cloned()
    }

    /// `$object->$name = $value` with `ARRAY_AS_PROPS`.
    pub fn set_property(&self, name: &[u8], value: Value) -> Option<Result<(), Thrown>> {
        if self.flags() & ARRAY_AS_PROPS == 0 {
            return None;
        }
        if let Ok(mut array) = self.array.write() {
            array.insert(Key::from_bytes(name), value);
        }
        Some(Ok(()))
    }

    /// `(array) $object`: the storage, or nothing with `STD_PROP_LIST`.
    pub fn properties(&self) -> PhpArray {
        if self.flags() & STD_PROP_LIST == 0 {
            self.get()
        } else {
            PhpArray::new()
        }
    }

    /// `count($object)`.
    pub fn count(&self) -> i64 {
        i64::try_from(self.get().len()).unwrap_or(i64::MAX)
    }

    /// `foreach ($object as $key => $value)`.
    pub fn pairs(&self) -> Vec<(Value, Value)> {
        self.get()
            .iter()
            .map(|(key, value)| (key.to_value(), value.clone()))
            .collect()
    }

    /// The `ArrayObject` methods by name.
    pub fn call(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let first = arguments.first();
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getarraycopy" => Value::Array(self.get()),
            "count" => Value::Int(self.count()),
            "getflags" => Value::Int(self.flags()),
            "setflags" => {
                self.set_flags(match first {
                    Some(Value::Int(flags)) => *flags,
                    _ => 0,
                });
                Value::Null
            }
            "offsetget" => self.offset_get(first.unwrap_or(&Value::Null)),
            "offsetexists" => Value::Bool(
                first
                    .and_then(Key::from_value)
                    .is_some_and(|key| self.get().get(&key).is_some()),
            ),
            "offsetset" => {
                return Some(
                    self.offset_set(first, arguments.get(1).cloned().unwrap_or_default())
                        .map(|()| Value::Null),
                );
            }
            "offsetunset" => {
                self.offset_unset(first.unwrap_or(&Value::Null));
                Value::Null
            }
            "append" => {
                return Some(
                    self.offset_set(None, first.cloned().unwrap_or_default())
                        .map(|()| Value::Null),
                );
            }
            "exchangearray" => {
                let old = self.get();
                self.exchange(object::to_array(first.unwrap_or(&Value::Null)));
                Value::Array(old)
            }
            _ => return None,
        }))
    }

    /// Whether `class` is `ArrayObject` or one of its interfaces.
    pub fn instance_of(class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        INTERFACES
            .iter()
            .any(|interface| interface.eq_ignore_ascii_case(class))
    }
}
