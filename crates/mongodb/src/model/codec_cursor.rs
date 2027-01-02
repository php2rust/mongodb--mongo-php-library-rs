//! `MongoDB\Model\CodecCursor`: a cursor whose documents a codec decodes,
//! and the cursor that `find()` and `aggregate()` return.
//!
//! Upstream: mongodb/mongodb src/Model/CodecCursor.php

#![expect(
    clippy::disallowed_types,
    reason = "the PHP object and its `foreach` iterators read one cursor"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::error_handler::{ErrorLevel, trigger};
use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson::TypeMap;
use php2rs_ext_mongodb::driver::{Cursor, Server};

use crate::codec::DocumentCodecObject;
use crate::exception;

/// `MongoDB\Model\CodecCursor`: a cursor whose documents a codec decodes, and
/// the cursor that `find()` and `aggregate()` return.
#[derive(Debug, Clone)]
pub struct CodecCursor {
    cursor: Cursor,
    codec: DocumentCodecObject,
    /// The decoded current document.
    current: Arc<Mutex<Option<Value>>>,
}

impl CodecCursor {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Model\\CodecCursor";

    /// `CodecCursor::fromCursor($cursor, $codec)`.
    pub fn from_cursor(cursor: Cursor, codec: DocumentCodecObject) -> Result<Self, Thrown> {
        cursor.set_parsed_type_map(TypeMap::bson())?;
        Ok(Self {
            cursor,
            codec,
            current: Arc::default(),
        })
    }

    fn state(&self) -> Result<MutexGuard<'_, Option<Value>>, Thrown> {
        self.current
            .lock()
            .map_err(|_| exception::runtime("The cursor is unusable after a panic"))
    }

    /// `current()`: the decoded document.
    pub fn current(&self) -> Result<Option<Value>, Thrown> {
        if let Some(current) = &*self.state()? {
            return Ok(Some(current.clone()));
        }
        let Some(document) = self.cursor.current() else {
            return Ok(None);
        };
        let decoded = self.codec.decode(&document)?;
        *self.state()? = Some(decoded.clone());
        Ok(Some(decoded))
    }

    /// `next()`.
    pub fn next(&self) -> Result<(), Thrown> {
        *self.state()? = None;
        self.cursor.next()
    }

    /// `rewind()`.
    pub fn rewind(&self) -> Result<(), Thrown> {
        *self.state()? = None;
        self.cursor.rewind()
    }

    /// `setTypeMap($typemap)`: not supported, with a PHP warning.
    #[expect(clippy::unused_self, reason = "the signature of the PHP method")]
    pub fn set_type_map(&self, _type_map: &PhpArray) -> Result<(), Thrown> {
        trigger(
            ErrorLevel::UserWarning,
            "Discarding type map for MongoDB\\Model\\CodecCursor::setTypeMap",
        )
    }
}

/// `MongoDB\Driver\CursorInterface`: the cursor of a read, which decodes
/// its documents when the collection or the operation has a codec.
#[derive(Debug, Clone)]
pub enum ResultCursor {
    /// `MongoDB\Driver\Cursor`.
    Driver(Cursor),
    /// `MongoDB\Model\CodecCursor`.
    Codec(CodecCursor),
}

impl ResultCursor {
    /// The driver's cursor.
    pub const fn inner(&self) -> &Cursor {
        match self {
            Self::Driver(cursor) => cursor,
            Self::Codec(cursor) => &cursor.cursor,
        }
    }

    /// `current()`: `None` when the cursor is not on a document.
    pub fn current(&self) -> Result<Option<Value>, Thrown> {
        match self {
            Self::Driver(cursor) => Ok(cursor.current()),
            Self::Codec(cursor) => cursor.current(),
        }
    }

    /// `key()`.
    pub fn key(&self) -> Option<i64> {
        self.inner().key()
    }

    /// `next()`.
    pub fn next(&self) -> Result<(), Thrown> {
        match self {
            Self::Driver(cursor) => cursor.next(),
            Self::Codec(cursor) => cursor.next(),
        }
    }

    /// `rewind()`.
    pub fn rewind(&self) -> Result<(), Thrown> {
        match self {
            Self::Driver(cursor) => cursor.rewind(),
            Self::Codec(cursor) => cursor.rewind(),
        }
    }

    /// `valid()`.
    pub fn valid(&self) -> bool {
        self.inner().valid()
    }

    /// `isDead()`.
    pub fn is_dead(&self) -> bool {
        self.inner().is_dead()
    }

    /// `getId()`.
    pub fn id(&self) -> Value {
        self.inner().id()
    }

    /// `(int) $cursor->getId()`.
    pub fn id_number(&self) -> i64 {
        self.inner().id_number()
    }

    /// `getServer()`.
    pub fn server(&self) -> Option<Server> {
        self.inner().server()
    }

    /// `setTypeMap($typemap)`.
    pub fn set_type_map(&self, type_map: &PhpArray) -> Result<(), Thrown> {
        match self {
            Self::Driver(cursor) => cursor.set_type_map(type_map),
            Self::Codec(cursor) => cursor.set_type_map(type_map),
        }
    }

    /// `toArray()`.
    pub fn to_array(&self) -> Result<Vec<Value>, Thrown> {
        self.documents().collect()
    }

    /// `foreach ($cursor as $document)`, as a Rust iterator.
    pub const fn documents(&self) -> Documents<'_> {
        Documents {
            cursor: self,
            step: Step::Start,
        }
    }

    /// The `\Iterator` of `foreach ($cursor ...)`.
    pub fn php_iterator(&self) -> Box<dyn PhpIterator + Send> {
        Box::new(CursorIterator(self.clone()))
    }

    /// The cursor as a PHP value.
    pub fn object(self) -> Value {
        match self {
            Self::Driver(cursor) => cursor.object(),
            Self::Codec(cursor) => Value::new_object(cursor),
        }
    }
}

/// Where a [`Documents`] iterator is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Start,
    Running,
    End,
}

/// A Rust iterator over the documents of a [`ResultCursor`].
#[derive(Debug)]
pub struct Documents<'a> {
    cursor: &'a ResultCursor,
    step: Step,
}

impl Iterator for Documents<'_> {
    type Item = Result<Value, Thrown>;

    fn next(&mut self) -> Option<Self::Item> {
        let moved = match self.step {
            Step::Start => self.cursor.rewind(),
            Step::Running => self.cursor.next(),
            Step::End => return None,
        };
        self.step = Step::Running;
        let current = moved.and_then(|()| self.cursor.current()).transpose();
        if !matches!(current, Some(Ok(_))) {
            self.step = Step::End;
        }
        current
    }
}

/// The `\Iterator` that `foreach` runs on a cursor.
struct CursorIterator(ResultCursor);

impl PhpIterator for CursorIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.0.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.0.valid())
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(self.0.current()?.unwrap_or_default())
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(self.0.key().map_or(Value::Null, Value::Int))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.0.next()
    }
}

impl PhpObject for CodecCursor {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            "MongoDB\\Driver\\CursorInterface",
            "Iterator",
            "Traversable",
        ]
        .iter()
        .any(|interface| interface.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }

    fn iterator(&self) -> Option<Result<Box<dyn PhpIterator>, Thrown>> {
        Some(Ok(Box::new(CursorIterator(ResultCursor::Codec(
            self.clone(),
        )))))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let cursor = ResultCursor::Codec(self.clone());
        Some(match name.to_ascii_lowercase().as_str() {
            "current" => self.current().map(Option::unwrap_or_default),
            "next" => self.next().map(|()| Value::Null),
            "rewind" => self.rewind().map(|()| Value::Null),
            "toarray" => cursor
                .to_array()
                .map(|documents| Value::Array(PhpArray::list(documents))),
            "settypemap" => self.set_type_map(&PhpArray::new()).map(|()| Value::Null),
            _ => return self.cursor.call_method(name, arguments),
        })
    }
}
