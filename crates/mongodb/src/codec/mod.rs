//! `MongoDB\Codec`: the interfaces that turn PHP values into BSON values
//! and back.
//!
//! Upstream: mongodb/mongodb src/Codec/Codec.php src/Codec/DecodeIfSupported.php src/Codec/Decoder.php src/Codec/EncodeIfSupported.php src/Codec/Encoder.php

use php2rs_compatibility_tools::value::{Thrown, Value};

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
