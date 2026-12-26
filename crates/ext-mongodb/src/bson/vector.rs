//! `MongoDB\BSON\VectorType` and the vector functions of
//! `MongoDB\BSON\Binary`: `fromVector()`, `getVectorType()` and
//! `toArray()`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::object::EnumCase;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};

use super::Binary;
use crate::exception;

/// `MongoDB\BSON\VectorType`: what the elements of a vector are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VectorType {
    /// `VectorType::Float32`.
    Float32,
    /// `VectorType::Int8`.
    Int8,
    /// `VectorType::PackedBit`.
    PackedBit,
}

impl VectorType {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\VectorType";

    /// The case name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Float32 => "Float32",
            Self::Int8 => "Int8",
            Self::PackedBit => "PackedBit",
        }
    }

    /// The case as a PHP value.
    pub fn value(self) -> Value {
        Value::Object(EnumCase::new(Self::CLASS, self.name(), None).object())
    }

    /// The first byte of the data.
    const fn code(self) -> u8 {
        match self {
            Self::Float32 => 0x27,
            Self::Int8 => 0x03,
            Self::PackedBit => 0x10,
        }
    }

    const fn from_code(code: u8) -> Option<Self> {
        match code {
            0x27 => Some(Self::Float32),
            0x03 => Some(Self::Int8),
            0x10 => Some(Self::PackedBit),
            _ => None,
        }
    }
}

fn expected(index: usize, what: &str, given: &str) -> Thrown {
    exception::invalid_argument(format!(
        "Expected vector[{index}] to be {what}, {given} given"
    ))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a vector holds 32-bit floats, as the extension stores PHP's floats"
)]
fn float32_bytes(index: usize, value: &Value) -> Result<[u8; 4], Thrown> {
    match value {
        Value::Float(float) => Ok((*float as f32).to_le_bytes()),
        other => Err(expected(index, "a float", &other.debug_type())),
    }
}

fn int8_byte(index: usize, value: &Value) -> Result<u8, Thrown> {
    let Value::Int(int) = value else {
        return Err(expected(index, "an integer", &value.debug_type()));
    };
    i8::try_from(*int)
        .map(|byte| byte.to_le_bytes()[0])
        .map_err(|_| expected(index, "a signed 8-bit integer", &int.to_string()))
}

fn bit(index: usize, value: &Value) -> Result<bool, Thrown> {
    match value {
        Value::Bool(bit) => Ok(*bit),
        Value::Int(0) => Ok(false),
        Value::Int(1) => Ok(true),
        Value::Int(int) => Err(expected(index, "0 or 1", &int.to_string())),
        other => Err(expected(index, "0, 1, or a boolean", &other.debug_type())),
    }
}

/// The type and the elements of a vector's data: `None` for data that is
/// not a vector.
fn parse(data: &[u8]) -> Option<(VectorType, u8, &[u8])> {
    let [code, padding, elements @ ..] = data else {
        return None;
    };
    let vector_type = VectorType::from_code(*code)?;
    let valid = match vector_type {
        VectorType::Float32 => *padding == 0 && elements.len() % 4 == 0,
        VectorType::Int8 => *padding == 0,
        // The bits that are not used are in the last byte, and are zero.
        VectorType::PackedBit => {
            *padding < 8
                && elements.last().map_or(*padding == 0, |last| {
                    last.trailing_zeros() >= u32::from(*padding)
                })
        }
    };
    valid.then_some((vector_type, *padding, elements))
}

/// Whether the data of a binary of the vector subtype is valid.
pub(super) fn is_valid(data: &[u8]) -> bool {
    parse(data).is_some()
}

impl Binary {
    /// `Binary::fromVector($vector, $vectorType)`.
    pub fn from_vector(vector: &PhpArray, vector_type: VectorType) -> Result<Self, Thrown> {
        if !vector.is_list() {
            return Err(exception::invalid_argument("Expected vector to be a list"));
        }
        let mut data = vec![vector_type.code(), 0];
        let elements = vector.values().enumerate();
        match vector_type {
            VectorType::Float32 => {
                for (index, value) in elements {
                    data.extend(float32_bytes(index, value)?);
                }
            }
            VectorType::Int8 => {
                for (index, value) in elements {
                    data.push(int8_byte(index, value)?);
                }
            }
            VectorType::PackedBit => {
                let bits = elements
                    .map(|(index, value)| bit(index, value))
                    .collect::<Result<Vec<_>, _>>()?;
                for byte in bits.chunks(8) {
                    data.push(
                        byte.iter()
                            .enumerate()
                            .filter(|(_, bit)| **bit)
                            .fold(0, |byte, (position, _)| byte | (0x80 >> position)),
                    );
                }
                let unused = bits.len().next_multiple_of(8) - bits.len();
                data[1] = u8::try_from(unused).unwrap_or_default();
            }
        }
        Ok(Self::from_parts(data, Self::TYPE_VECTOR))
    }

    fn vector(&self) -> Result<(VectorType, u8, &[u8]), Thrown> {
        if self.subtype() != Self::TYPE_VECTOR {
            return Err(exception::logic(format!(
                "Expected Binary of type vector (9) but it is {}",
                self.subtype()
            )));
        }
        parse(self.data().as_bytes())
            .ok_or_else(|| exception::invalid_argument("Binary vector data is invalid"))
    }

    /// `getVectorType()`: a `LogicException` for another subtype.
    pub fn vector_type(&self) -> Result<VectorType, Thrown> {
        self.vector().map(|(vector_type, ..)| vector_type)
    }

    /// `toArray()`: the elements of a vector; a `LogicException` for
    /// another subtype.
    pub fn to_array(&self) -> Result<PhpArray, Thrown> {
        let (vector_type, padding, elements) = self.vector()?;
        Ok(match vector_type {
            VectorType::Float32 => PhpArray::list(
                elements
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|bytes| Value::Float(f64::from(f32::from_le_bytes(*bytes)))),
            ),
            VectorType::Int8 => PhpArray::list(
                elements
                    .iter()
                    .map(|byte| Value::Int(i64::from(i8::from_le_bytes([*byte])))),
            ),
            VectorType::PackedBit => PhpArray::list(
                elements
                    .iter()
                    .flat_map(|byte| {
                        (0..8).map(move |bit| Value::Int(i64::from(byte >> (7 - bit) & 1)))
                    })
                    .take(elements.len() * 8 - usize::from(padding)),
            ),
        })
    }
}
