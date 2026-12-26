//! The options that `Client`, `Database` and `Collection` keep and pass to
//! their operations.
//!
//! Upstream: mongodb/mongodb src/Collection.php src/Database.php

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::driver::{Manager, ReadConcern, ReadPreference, WriteConcern};

use crate::builder::BuilderEncoder;
use crate::codec::{DocumentCodecObject, EncoderObject};
use crate::exception;
use crate::functions::{
    builder_encode, extract_read_preference_from_options, is_in_transaction, option,
    select_server_for_aggregate_write_stage,
};
use crate::model::{BsonArray, BsonDocument};
use crate::operation::Check;

/// `DEFAULT_TYPE_MAP`: `BSONArray`s, and `BSONDocument`s for documents
/// and the root.
pub fn default_type_map() -> PhpArray {
    PhpArray::from_iter([
        ("array", Value::from(BsonArray::CLASS)),
        ("document", Value::from(BsonDocument::CLASS)),
        ("root", Value::from(BsonDocument::CLASS)),
    ])
}

/// The concerns and type map a database or collection carries, kept as
/// the objects given (so `__debugInfo()` shows the same objects).
#[derive(Debug, Clone)]
pub struct Settings {
    pub(crate) read_concern: ReadConcern,
    pub(crate) read_preference: ReadPreference,
    pub(crate) type_map: PhpArray,
    pub(crate) write_concern: WriteConcern,
    read_concern_object: Value,
    read_preference_object: Value,
    write_concern_object: Value,
    pub(crate) auto_encryption_enabled: bool,
    pub(crate) builder_encoder: Value,
    codec: Option<Value>,
}

/// The default `builderEncoder` option.
pub(crate) fn default_builder_encoder() -> Value {
    EncoderObject::new("MongoDB\\Builder\\BuilderEncoder", BuilderEncoder::new()).object()
}

/// The option `name` as an object of class `T`, or a type error.
fn object_of<'a, T: PhpObject>(
    options: &'a PhpArray,
    name: &str,
    class: &str,
) -> Result<Option<(&'a T, &'a Value)>, Thrown> {
    match option(options, name) {
        None => Ok(None),
        Some(value @ Value::Object(object)) => object
            .downcast_ref::<T>()
            .map(|typed| Some((typed, value)))
            .ok_or_else(|| exception::invalid_type(&format!("\"{name}\" option"), value, &[class])),
        Some(value) => Err(exception::invalid_type(
            &format!("\"{name}\" option"),
            value,
            &[class],
        )),
    }
}

impl Settings {
    /// The constructor checks of `Database` and `Collection` (`codec` too
    /// for a collection).
    pub(crate) fn from_options(
        manager: &Manager,
        options: &PhpArray,
        with_codec: bool,
    ) -> Result<Self, Thrown> {
        let check = Check(options);
        check.builder_encoder()?;
        if with_codec {
            check.codec()?;
        }
        let read_concern = object_of::<ReadConcern>(options, "readConcern", ReadConcern::CLASS)?;
        let read_preference =
            object_of::<ReadPreference>(options, "readPreference", ReadPreference::CLASS)?;
        let type_map = match option(options, "typeMap") {
            None => default_type_map(),
            Some(Value::Array(type_map)) => type_map.clone(),
            Some(other) => {
                return Err(exception::invalid_type(
                    "\"typeMap\" option",
                    other,
                    &["array"],
                ));
            }
        };
        let write_concern =
            object_of::<WriteConcern>(options, "writeConcern", WriteConcern::CLASS)?;
        let auto_encryption_enabled = match option(options, "autoEncryptionEnabled") {
            None => false,
            Some(Value::Bool(enabled)) => *enabled,
            Some(other) => {
                return Err(exception::invalid_type(
                    "\"autoEncryptionEnabled\" option",
                    other,
                    &["boolean"],
                ));
            }
        };
        let (read_concern, read_concern_object) = read_concern.map_or_else(
            || {
                (
                    manager.read_concern().clone(),
                    manager.read_concern().clone().object(),
                )
            },
            |(typed, value)| (typed.clone(), value.clone()),
        );
        let (read_preference, read_preference_object) = read_preference.map_or_else(
            || {
                (
                    manager.read_preference().clone(),
                    manager.read_preference().clone().object(),
                )
            },
            |(typed, value)| (typed.clone(), value.clone()),
        );
        let (write_concern, write_concern_object) = write_concern.map_or_else(
            || {
                (
                    manager.write_concern().clone(),
                    manager.write_concern().clone().object(),
                )
            },
            |(typed, value)| (typed.clone(), value.clone()),
        );
        Ok(Self {
            read_concern,
            read_preference,
            type_map,
            write_concern,
            read_concern_object,
            read_preference_object,
            write_concern_object,
            auto_encryption_enabled,
            builder_encoder: option(options, "builderEncoder")
                .cloned()
                .unwrap_or_else(default_builder_encoder),
            codec: option(options, "codec").filter(|_| with_codec).cloned(),
        })
    }

    /// The `__debugInfo()` entries.
    pub(crate) fn debug_info(&self) -> PhpArray {
        PhpArray::from_iter([
            ("builderEncoder", self.builder_encoder.clone()),
            ("readConcern", self.read_concern_object.clone()),
            ("readPreference", self.read_preference_object.clone()),
            ("typeMap", Value::Array(self.type_map.clone())),
            ("writeConcern", self.write_concern_object.clone()),
        ])
    }

    /// `$options += [...]`: the options a child database or collection
    /// inherits.
    pub(crate) fn inherited(&self, options: &PhpArray) -> PhpArray {
        let mut merged = options.clone();
        for (name, value) in [
            ("builderEncoder", self.builder_encoder.clone()),
            ("readConcern", self.read_concern_object.clone()),
            ("readPreference", self.read_preference_object.clone()),
            ("typeMap", Value::Array(self.type_map.clone())),
            ("writeConcern", self.write_concern_object.clone()),
            (
                "autoEncryptionEnabled",
                Value::Bool(self.auto_encryption_enabled),
            ),
        ] {
            if merged.get(&Key::from(name)).is_none() {
                merged.insert(name, value);
            }
        }
        merged
    }

    /// `inheritReadConcern()`.
    pub(crate) fn inherit_read_concern(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "readConcern").is_none() && !is_in_transaction(&options) {
            options.insert("readConcern", self.read_concern_object.clone());
        }
        options
    }

    /// `inheritReadPreference()`.
    pub(crate) fn inherit_read_preference(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "readPreference").is_none() && !is_in_transaction(&options) {
            options.insert("readPreference", self.read_preference_object.clone());
        }
        options
    }

    /// `inheritReadOptions()`.
    pub(crate) fn inherit_read_options(&self, options: &PhpArray) -> PhpArray {
        self.inherit_read_preference(&self.inherit_read_concern(options))
    }

    /// `inheritWriteOptions()`.
    pub(crate) fn inherit_write_concern(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "writeConcern").is_none() && !is_in_transaction(&options) {
            options.insert("writeConcern", self.write_concern_object.clone());
        }
        options
    }

    /// `inheritTypeMap()`.
    pub(crate) fn inherit_type_map(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "typeMap").is_none() && option(&options, "codec").is_none() {
            options.insert("typeMap", Value::Array(self.type_map.clone()));
        }
        options
    }

    /// `$options['typeMap'] ??= $this->typeMap`.
    pub(crate) fn default_type_map(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "typeMap").is_none() {
            options.insert("typeMap", Value::Array(self.type_map.clone()));
        }
        options
    }

    /// `getCodec()`.
    pub(crate) fn codec(&self) -> Option<&DocumentCodecObject> {
        self.codec.as_ref()?.as_object()?.downcast_ref()
    }

    /// The codec as the option's value: `null` without one.
    pub(crate) fn codec_value(&self) -> Value {
        self.codec.clone().unwrap_or_default()
    }

    /// `inheritCodec()`.
    pub(crate) fn inherit_codec(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        if option(&options, "typeMap").is_none() && options.get(&Key::from("codec")).is_none() {
            options.insert("codec", self.codec_value());
        }
        options
    }

    /// `inheritCodecOrTypeMap()`.
    pub(crate) fn inherit_codec_or_type_map(&self, options: &PhpArray) -> PhpArray {
        if option(options, "typeMap").is_some() {
            return options.clone();
        }
        if self.codec.is_none() || options.get(&Key::from("codec")).is_some() {
            return self.inherit_type_map(options);
        }
        self.inherit_codec(options)
    }

    /// `inheritBuilderEncoder()`: the encoder replaces the option.
    pub(crate) fn inherit_builder_encoder(&self, options: &PhpArray) -> PhpArray {
        let mut options = options.clone();
        options.insert("builderEncoder", self.builder_encoder.clone());
        options
    }

    /// `$this->builderEncoder->encodeIfSupported($value)`.
    pub(crate) fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        builder_encode(Some(&self.builder_encoder), value)
    }
}

/// The manager or the pinned manager of the server that runs an
/// aggregation. `select_server()` costs a command, so it is used only
/// where the choice of the server depends on it.
pub(crate) fn aggregate_manager(
    manager: &Manager,
    has_write_stage: bool,
    options: &mut PhpArray,
) -> Result<Manager, Thrown> {
    let is_primary = extract_read_preference_from_options(options)
        .is_none_or(|preference| preference.mode() == ReadPreference::PRIMARY);
    if has_write_stage && !is_primary {
        return select_server_for_aggregate_write_stage(manager, options)
            .map(|server| server.manager().clone());
    }
    Ok(manager.clone())
}
