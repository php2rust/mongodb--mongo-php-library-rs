//! `MongoDB\Model\BSONIterator`: the documents in a string of concatenated
//! BSON documents.
//!
//! Upstream: mongodb/mongodb src/Model/BSONIterator.php

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::{Document, TypeMap};

use crate::exception;
use crate::functions::option;

/// The bytes that hold a document's length.
const BSON_SIZE: usize = 4;

/// `MongoDB\Model\BSONIterator`: the documents in a string of concatenated BSON
/// documents.
#[derive(Debug)]
pub struct BsonIterator {
    buffer: Vec<u8>,
    type_map: TypeMap,
    current: Option<Value>,
    key: i64,
    position: usize,
}

impl BsonIterator {
    /// `new BSONIterator($data, $options)`: `typeMap`.
    pub fn new(data: impl Into<Vec<u8>>, options: &PhpArray) -> Result<Self, Thrown> {
        let type_map = option(options, "typeMap");
        if let Some(value) = type_map
            && !matches!(value, Value::Array(_))
        {
            return Err(exception::invalid_type(
                "\"typeMap\" option",
                value,
                &["array"],
            ));
        }
        Ok(Self {
            buffer: data.into(),
            type_map: TypeMap::from_value(type_map)?,
            current: None,
            key: 0,
            position: 0,
        })
    }

    fn advance(&mut self) -> Result<(), Thrown> {
        let rest = self.buffer.get(self.position..).unwrap_or_default();
        if rest.is_empty() {
            return Ok(());
        }
        let remaining = rest.len();
        let Some(length) = rest.first_chunk::<BSON_SIZE>() else {
            return Err(exception::unexpected_value(format!(
                "Expected at least {BSON_SIZE} bytes; {remaining} remaining"
            )));
        };
        let length = u32::from_le_bytes(*length);
        let document = usize::try_from(length)
            .ok()
            .and_then(|length| rest.get(..length))
            .ok_or_else(|| {
                exception::unexpected_value(format!(
                    "Expected {length} bytes; {remaining} remaining"
                ))
            })?;
        self.current = Some(Document::from_bson(document)?.to_php(&self.type_map)?);
        self.position += document.len();
        Ok(())
    }
}

impl PhpIterator for BsonIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.key = 0;
        self.position = 0;
        self.current = None;
        self.advance()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.current.is_some())
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(self.current.clone().unwrap_or_default())
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(Value::Int(self.key))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.key += 1;
        self.current = None;
        self.advance()
    }
}
