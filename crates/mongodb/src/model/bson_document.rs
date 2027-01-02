//! `MongoDB\Model\BSONDocument`: a BSON document decoded as an
//! `ArrayObject` whose entries are also its properties.
//!
//! Upstream: mongodb/mongodb src/Model/BSONDocument.php

use php2rs_compatibility_tools::value::deep_clone::{DeepCloner, NotInstantiable};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{
    Object, PhpArray, PhpObject, Thrown, Value, object, value,
};
use php2rs_ext_mongodb::bson;

use super::array_object::{ARRAY_AS_PROPS, ArrayStorage};
use crate::functions::recursive_copy;

/// `MongoDB\Model\BSONDocument`: a BSON document decoded as an `ArrayObject`
/// whose entries are also its properties.
#[derive(Debug, Default)]
pub struct BsonDocument {
    storage: ArrayStorage,
}

impl BsonDocument {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\BSONDocument";

    /// `new BSONDocument($input)`, with `ARRAY_AS_PROPS`.
    pub const fn new(input: PhpArray) -> Self {
        Self {
            storage: ArrayStorage::new(input, ARRAY_AS_PROPS),
        }
    }

    /// `new BSONDocument($object)`: a `stdClass`'s properties.
    pub fn from_std_class(input: &StdClass) -> Self {
        Self::new(input.properties())
    }

    /// `BSONDocument::__set_state($properties)`.
    pub fn set_state(properties: PhpArray) -> Self {
        let object = Self::default();
        object.storage.exchange(properties);
        object
    }

    /// `getArrayCopy()`.
    pub fn get_array_copy(&self) -> PhpArray {
        self.storage.get()
    }

    /// `getFlags()`.
    pub fn flags(&self) -> i64 {
        self.storage.flags()
    }

    /// `bsonSerialize()`: the entries as a `stdClass`.
    pub fn bson_serialize(&self) -> Value {
        StdClass::object(self.storage.get())
    }

    /// `bsonUnserialize($data)`.
    pub fn bson_unserialize(&self, data: PhpArray) {
        self.storage.exchange(data);
        self.storage.set_flags(ARRAY_AS_PROPS);
    }

    /// `jsonSerialize()`: as `bsonSerialize()`.
    pub fn json_serialize(&self) -> Value {
        self.bson_serialize()
    }

    /// `clone $object`: each entry copied by `recursive_copy()`.
    #[must_use]
    pub fn clone_object(&self) -> Self {
        let copy = self
            .storage
            .get()
            .iter()
            .map(|(key, value)| (key.clone(), recursive_copy(value)))
            .collect();
        Self {
            storage: ArrayStorage::new(copy, self.storage.flags()),
        }
    }

    /// The object as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for BsonDocument {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        self.storage.properties()
    }

    fn instance_of(&self, class: &str) -> bool {
        ArrayStorage::instance_of(class)
            || [
                "JsonSerializable",
                bson::TYPE,
                bson::SERIALIZABLE,
                bson::UNSERIALIZABLE,
            ]
            .iter()
            .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn deep_clone(&self, _cloner: &mut DeepCloner) -> Result<Object, NotInstantiable> {
        Ok(value::new_object(self.clone_object()))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        Some(Ok(self.json_serialize()))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "bsonserialize" => Some(Ok(self.bson_serialize())),
            "jsonserialize" => Some(Ok(self.json_serialize())),
            "bsonunserialize" => {
                self.bson_unserialize(object::to_array(arguments.first().unwrap_or(&Value::Null)));
                Some(Ok(Value::Null))
            }
            _ => self.storage.call(name, arguments),
        }
    }

    fn property(&self, name: &[u8]) -> Option<Value> {
        self.storage.property(name)
    }

    fn set_property(&self, name: &[u8], value: Value) -> Option<Result<(), Thrown>> {
        self.storage.set_property(name, value)
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(self.storage.offset_get(offset)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(self.storage.offset_isset(offset)))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(self.storage.offset_set(offset, value))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        self.storage.offset_unset(offset);
        Some(Ok(()))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(Ok(self.storage.count()))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(Ok(self.storage.pairs()))
    }
}
