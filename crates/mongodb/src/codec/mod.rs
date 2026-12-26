//! `MongoDB\Codec`: the interfaces that turn PHP values into BSON values
//! and back.
//!
//! Upstream: mongodb/mongodb src/Codec/Codec.php src/Codec/DecodeIfSupported.php src/Codec/Decoder.php src/Codec/EncodeIfSupported.php src/Codec/Encoder.php src/Codec/DocumentCodec.php

#![expect(
    clippy::disallowed_types,
    reason = "a codec is one PHP object that clients, collections and operations share"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson::Document;

/// `MongoDB\Codec\Encoder`, with the `EncodeIfSupported` trait as the
/// provided method.
pub trait Encoder: Send + Sync {
    /// `canEncode($value)`.
    fn can_encode(&self, value: &Value) -> bool;

    /// `encode($value)`: the BSON value; an
    /// `UnsupportedValueException` when the encoder does not support
    /// `value`.
    fn encode(&self, value: &Value) -> Result<Value, Thrown>;

    /// `encodeIfSupported($value)`: `value` itself when the encoder does
    /// not support it.
    fn encode_if_supported(&self, value: &Value) -> Result<Value, Thrown> {
        if self.can_encode(value) {
            self.encode(value)
        } else {
            Ok(value.clone())
        }
    }
}

/// `MongoDB\Codec\Decoder`, with the `DecodeIfSupported` trait as the
/// provided method.
pub trait Decoder: Send + Sync {
    /// `canDecode($value)`.
    fn can_decode(&self, value: &Value) -> bool;

    /// `decode($value)`: the PHP value; an `UnsupportedValueException`
    /// when the decoder does not support `value`.
    fn decode(&self, value: &Value) -> Result<Value, Thrown>;

    /// `decodeIfSupported($value)`: `value` itself when the decoder does
    /// not support it.
    fn decode_if_supported(&self, value: &Value) -> Result<Value, Thrown> {
        if self.can_decode(value) {
            self.decode(value)
        } else {
            Ok(value.clone())
        }
    }
}

/// `MongoDB\Codec\Codec`: a decoder and an encoder.
pub trait Codec: Decoder + Encoder {}

impl<T: Decoder + Encoder> Codec for T {}

/// `MongoDB\Codec\DocumentCodec`: a codec whose BSON values are documents
/// and whose PHP values are objects.
///
/// [`DocumentCodecObject`] checks the two types, as the return types of
/// the PHP interface do.
pub trait DocumentCodec: Codec {}

/// `TypeError` for a method that returns a value of the wrong type.
fn return_type(class: &str, method: &str, expected: &str, value: &Value) -> Thrown {
    Thrown::new(
        "TypeError",
        format!(
            "{class}::{method}(): Return value must be of type {expected}, {} returned",
            value.debug_type()
        ),
        0,
    )
}

/// An encoder as a PHP value: the `builderEncoder` option.
#[derive(Clone)]
pub struct EncoderObject {
    class: String,
    encoder: Arc<dyn Encoder>,
}

impl EncoderObject {
    /// The interface that the option needs.
    pub const INTERFACE: &'static str = "MongoDB\\Codec\\Encoder";

    /// The encoder, as an object of the PHP class `class`.
    pub fn new(class: &str, encoder: impl Encoder + 'static) -> Self {
        Self {
            class: class.to_owned(),
            encoder: Arc::new(encoder),
        }
    }

    /// The encoder as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }

    /// The encoder.
    pub fn encoder(&self) -> &dyn Encoder {
        &*self.encoder
    }
}

impl fmt::Debug for EncoderObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("EncoderObject").field(&self.class).finish()
    }
}

impl PhpObject for EncoderObject {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class
            .trim_start_matches('\\')
            .eq_ignore_ascii_case(Self::INTERFACE)
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let value = arguments.first().unwrap_or(&Value::Null);
        match name.to_ascii_lowercase().as_str() {
            "canencode" => Some(Ok(Value::Bool(self.encoder.can_encode(value)))),
            "encode" => Some(self.encoder.encode(value)),
            "encodeifsupported" => Some(self.encoder.encode_if_supported(value)),
            _ => None,
        }
    }
}

/// A document codec as a PHP value: the `codec` option.
#[derive(Clone)]
pub struct DocumentCodecObject {
    class: String,
    codec: Arc<dyn DocumentCodec>,
}

impl DocumentCodecObject {
    /// The interface that the option needs.
    pub const INTERFACE: &'static str = "MongoDB\\Codec\\DocumentCodec";

    /// The codec, as an object of the PHP class `class`.
    pub fn new(class: &str, codec: impl DocumentCodec + 'static) -> Self {
        Self {
            class: class.to_owned(),
            codec: Arc::new(codec),
        }
    }

    /// The codec as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }

    /// `encode($value)`: a `MongoDB\BSON\Document`.
    pub fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        let encoded = self.codec.encode(value)?;
        match &encoded {
            Value::Object(object) if object.downcast_ref::<Document>().is_some() => Ok(encoded),
            other => Err(return_type(&self.class, "encode", Document::CLASS, other)),
        }
    }

    /// `decode($value)`: an object.
    pub fn decode(&self, value: &Value) -> Result<Value, Thrown> {
        let decoded = self.codec.decode(value)?;
        match &decoded {
            Value::Object(_) => Ok(decoded),
            other => Err(return_type(&self.class, "decode", "object", other)),
        }
    }
}

impl fmt::Debug for DocumentCodecObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DocumentCodecObject")
            .field(&self.class)
            .finish()
    }
}

impl PhpObject for DocumentCodecObject {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            Self::INTERFACE,
            "MongoDB\\Codec\\Codec",
            "MongoDB\\Codec\\Decoder",
            EncoderObject::INTERFACE,
        ]
        .iter()
        .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let value = arguments.first().unwrap_or(&Value::Null);
        match name.to_ascii_lowercase().as_str() {
            "canencode" => Some(Ok(Value::Bool(self.codec.can_encode(value)))),
            "candecode" => Some(Ok(Value::Bool(self.codec.can_decode(value)))),
            "encode" => Some(self.encode(value)),
            "decode" => Some(self.decode(value)),
            "encodeifsupported" => Some(self.codec.encode_if_supported(value)),
            "decodeifsupported" => Some(self.codec.decode_if_supported(value)),
            _ => None,
        }
    }
}
