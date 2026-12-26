//! `MongoDB\Driver\Cursor`: the results of a query or command, read in
//! batches and decoded through the cursor's type map.
//!
//! Upstream: none

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use mongodb::{bson, sync};
use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};

use super::Session;
use super::error::from_driver_error;
use crate::bson::{Int64, TypeMap, to_php};
use crate::exception;

/// Where a cursor's documents come from.
pub enum Source {
    /// Documents already read: a command's reply.
    Batch(VecDeque<bson::Document>),
    /// A server-side cursor.
    Driver(sync::Cursor<bson::Document>),
    /// A server-side cursor of a session (a `Session` object).
    Session(sync::SessionCursor<bson::Document>, Object),
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Batch(batch) => write!(f, "Batch({})", batch.len()),
            Self::Driver(_) => f.write_str("Driver"),
            Self::Session(..) => f.write_str("Session"),
        }
    }
}

/// How far a cursor has been iterated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Nothing read yet.
    Fresh,
    /// At the first document (`rewind()` ran).
    First,
    /// Past the first document: the cursor cannot rewind.
    Advanced,
}

#[derive(Debug)]
struct State {
    source: Source,
    type_map: TypeMap,
    key: i64,
    current: Option<Value>,
    phase: Phase,
    dead: bool,
}

impl State {
    fn fetch(&mut self) -> Result<(), Thrown> {
        let document = match &mut self.source {
            Source::Batch(batch) => batch.pop_front(),
            Source::Driver(cursor) => cursor
                .next()
                .transpose()
                .map_err(|error| from_driver_error(&error))?,
            Source::Session(cursor, session) => {
                let session = session
                    .downcast_ref::<Session>()
                    .ok_or_else(|| exception::logic("The cursor's session is not a session"))?;
                session.with(|session| {
                    cursor
                        .next(session)
                        .transpose()
                        .map_err(|error| from_driver_error(&error))
                })?
            }
        };
        self.current = if let Some(document) = document {
            Some(to_php(&document, &self.type_map)?)
        } else {
            self.dead = true;
            None
        };
        Ok(())
    }

    fn rewind(&mut self) -> Result<(), Thrown> {
        if self.phase == Phase::Advanced {
            return Err(exception::logic(
                "Cursors cannot rewind after starting iteration",
            ));
        }
        if self.phase == Phase::Fresh {
            self.phase = Phase::First;
            self.fetch()?;
        }
        Ok(())
    }

    fn next(&mut self) -> Result<(), Thrown> {
        if self.phase == Phase::Fresh {
            self.rewind()?;
        }
        self.phase = Phase::Advanced;
        if self.current.is_some() {
            self.key += 1;
            self.fetch()?;
        }
        Ok(())
    }
}

/// `MongoDB\Driver\CursorId` (ext-mongodb 2 gives an `Int64` from
/// `getId()`; this class remains for `CursorInterface` users).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorId(pub i64);

/// `MongoDB\Driver\Cursor`.
#[derive(Debug, Clone)]
pub struct Cursor {
    #[expect(
        clippy::disallowed_types,
        reason = "the PHP object, its `foreach` iterators and Rust iterators read one server cursor"
    )]
    state: Arc<Mutex<State>>,
    id: i64,
}

impl Cursor {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Cursor";

    pub(crate) fn new(source: Source, id: i64) -> Self {
        #[expect(clippy::disallowed_types, reason = "see `Cursor::state`")]
        Self {
            state: Arc::new(Mutex::new(State {
                source,
                type_map: TypeMap::default(),
                key: 0,
                current: None,
                phase: Phase::Fresh,
                dead: false,
            })),
            id,
        }
    }

    /// A cursor over documents already read.
    pub(crate) fn from_documents(documents: Vec<bson::Document>) -> Self {
        Self::new(Source::Batch(documents.into()), 0)
    }

    fn state(&self) -> Result<MutexGuard<'_, State>, Thrown> {
        self.state
            .lock()
            .map_err(|_| exception::logic("The cursor is unusable after a panic"))
    }

    /// `setTypeMap($typemap)`.
    pub fn set_type_map(&self, type_map: &PhpArray) -> Result<(), Thrown> {
        let type_map = TypeMap::from_php(type_map)?;
        self.state()?.type_map = type_map;
        Ok(())
    }

    /// Sets an already parsed type map.
    pub fn set_parsed_type_map(&self, type_map: TypeMap) -> Result<(), Thrown> {
        self.state()?.type_map = type_map;
        Ok(())
    }

    /// `toArray()`: every remaining document, from the start.
    pub fn to_array(&self) -> Result<Vec<Value>, Thrown> {
        self.documents().collect()
    }

    /// `foreach ($cursor as $document)`, as a Rust iterator.
    pub fn documents(&self) -> CursorIter {
        CursorIter {
            cursor: self.clone(),
            started: false,
        }
    }

    /// `getId()`: the server's cursor id when the cursor was created.
    pub fn id(&self) -> Value {
        Int64::new(self.id).object()
    }

    /// `isDead()`: every document has been read.
    pub fn is_dead(&self) -> bool {
        self.state().is_ok_and(|state| state.dead)
    }

    /// The `\Iterator` of `foreach ($cursor ...)`.
    pub fn php_iterator(&self) -> Box<dyn PhpIterator + Send> {
        Box::new(CursorIterator(self.clone()))
    }

    /// The cursor as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

/// A Rust iterator over a cursor's documents (`rewind()`, then `valid()`,
/// `current()` and `next()`).
#[derive(Debug)]
pub struct CursorIter {
    cursor: Cursor,
    started: bool,
}

impl Iterator for CursorIter {
    type Item = Result<Value, Thrown>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut state = match self.cursor.state() {
            Ok(state) => state,
            Err(thrown) => return Some(Err(thrown)),
        };
        let step = if self.started {
            state.next()
        } else {
            self.started = true;
            state.rewind()
        };
        if let Err(thrown) = step {
            return Some(Err(thrown));
        }
        state.current.clone().map(Ok)
    }
}

/// The `\Iterator` `foreach` runs on a cursor object.
struct CursorIterator(Cursor);

impl PhpIterator for CursorIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.0.state()?.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.0.state()?.current.is_some())
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(self.0.state()?.current.clone().unwrap_or_default())
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        let state = self.0.state()?;
        Ok(if state.current.is_some() {
            Value::Int(state.key)
        } else {
            Value::Null
        })
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.0.state()?.next()
    }
}

impl PhpObject for Cursor {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        [
            "MongoDB\\Driver\\CursorInterface",
            "Iterator",
            "Traversable",
        ]
        .iter()
        .any(|interface| class.eq_ignore_ascii_case(interface))
    }

    fn iterator(&self) -> Option<Result<Box<dyn PhpIterator>, Thrown>> {
        Some(Ok(Box::new(CursorIterator(self.clone()))))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let mut iterator = CursorIterator(self.clone());
        Some(match name.to_ascii_lowercase().as_str() {
            "settypemap" => match arguments.first() {
                Some(Value::Array(type_map)) => self.set_type_map(type_map).map(|()| Value::Null),
                _ => Err(exception::type_error(
                    "MongoDB\\Driver\\Cursor::setTypeMap(): Argument #1 ($typemap) must be of type array",
                )),
            },
            "toarray" => self
                .to_array()
                .map(|values| Value::Array(PhpArray::list(values))),
            "getid" => Ok(self.id()),
            "isdead" => Ok(Value::Bool(self.is_dead())),
            "rewind" => iterator.rewind().map(|()| Value::Null),
            "valid" => iterator.valid().map(Value::Bool),
            "current" => iterator.current(),
            "key" => iterator.key(),
            "next" => iterator.next().map(|()| Value::Null),
            _ => return None,
        })
    }
}
