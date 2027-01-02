//! `MongoDB\Driver\Cursor`: the results of a query or command, read in
//! batches and decoded through the cursor's type map.
//!
//! Upstream: none

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use mongodb::bson::{self, Bson};
use mongodb::sync::ClientSession;
use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};

use super::observer::Operation;
use super::{Manager, Server, Session};
use crate::bson::{Int64, TypeMap, from_php, to_php};
use crate::exception;

/// libmongoc's `MONGOC_ERROR_CURSOR_INVALID_CURSOR`.
const CURSOR_INVALID: i64 = 16;

/// The session of a cursor: each getMore command must be in the session
/// of the command that opened the cursor.
pub enum CursorSession {
    /// A session of the cursor alone.
    Own(Box<ClientSession>),
    /// The `Session` object of the execute options.
    Given(Object),
}

/// How a cursor reads its next batches.
pub struct GetMore {
    pub manager: Manager,
    pub database: String,
    pub collection: String,
    pub session: Option<CursorSession>,
    /// The `batchSize`, or 0.
    pub batch_size: i64,
    /// The number of documents that the cursor can give, or 0.
    pub limit: i64,
    pub max_await_time_ms: Option<i64>,
    pub comment: Option<Bson>,
    /// The operation of the next batches.
    pub operation: Operation,
}

impl GetMore {
    /// Runs a command of the cursor on the cursor's server.
    fn run(&mut self, command: bson::Document) -> Result<bson::Document, Thrown> {
        let Self {
            manager,
            database,
            session,
            ..
        } = self;
        match session {
            Some(CursorSession::Own(session)) => {
                manager.run_in_session(database, command, None, session)
            }
            Some(CursorSession::Given(object)) => {
                let session = object
                    .downcast_ref::<Session>()
                    .ok_or_else(|| exception::logic("The cursor's session is not a session"))?;
                let reply = session
                    .with(|session| manager.run_in_session(database, command, None, session))?;
                session.record_reply(&reply);
                Ok(reply)
            }
            None => manager.run_plain(database, command, None),
        }
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of the cursor"
)]
struct State {
    /// The documents of the current batch that are not read yet.
    batch: VecDeque<bson::Document>,
    /// The server's cursor id; 0 when the server has no more batches.
    id: i64,
    more: Option<GetMore>,
    server: Option<Server>,
    type_map: TypeMap,
    /// The number of documents read.
    count: i64,
    /// The document at the cursor's position, and its PHP value once
    /// `rewind()` or `next()` made it.
    document: Option<bson::Document>,
    current: Option<Value>,
    /// The position, as `key()` gives it.
    index: i64,
    /// Whether the first document was asked for.
    advanced: bool,
    /// Whether the last batch is used, or a getMore command failed.
    done: bool,
    /// The error of a getMore command: each later move gives it again.
    failure: Option<Thrown>,
}

impl fmt::Debug for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("State")
            .field("id", &self.id)
            .field("batch", &self.batch.len())
            .field("index", &self.index)
            .field("done", &self.done)
            .finish_non_exhaustive()
    }
}

/// The id and the documents of a reply's `cursor` document.
pub fn cursor_reply(reply: &bson::Document, batch: &str) -> Option<(i64, Vec<bson::Document>)> {
    let cursor = reply.get_document("cursor").ok()?;
    let id = match cursor.get("id") {
        Some(Bson::Int64(id)) => *id,
        Some(Bson::Int32(id)) => i64::from(*id),
        _ => return None,
    };
    let documents = cursor
        .get_array(batch)
        .ok()?
        .iter()
        .filter_map(|document| document.as_document().cloned())
        .collect();
    Some((id, documents))
}

impl State {
    /// Moves to the next document, with one getMore command at most.
    fn advance(&mut self) -> Result<(), Thrown> {
        self.document = None;
        if let Some(failure) = &self.failure {
            return Err(failure.clone());
        }
        if self.done {
            return Err(Thrown::new(
                exception::RUNTIME_EXCEPTION,
                "Cannot advance a completed or failed cursor.",
                CURSOR_INVALID,
            ));
        }
        self.document = self.batch.pop_front();
        if self.document.is_none() && self.id != 0 {
            if let Err(thrown) = self.get_more() {
                self.done = true;
                self.failure = Some(thrown.clone());
                return Err(thrown);
            }
            self.document = self.batch.pop_front();
        }
        if self.document.is_some() {
            self.count += 1;
        } else if self.id == 0 {
            self.done = true;
        }
        Ok(())
    }

    fn get_more(&mut self) -> Result<(), Thrown> {
        let Some(more) = &mut self.more else {
            self.id = 0;
            return Ok(());
        };
        let mut command = bson::doc! { "getMore": self.id, "collection": more.collection.as_str() };
        let mut size = more.batch_size;
        if more.limit > 0 {
            let remaining = more.limit - self.count;
            size = if size == 0 {
                remaining
            } else {
                size.min(remaining)
            };
        }
        if size > 0 {
            command.insert("batchSize", size);
        }
        if let Some(ms) = more.max_await_time_ms {
            command.insert("maxTimeMS", ms);
        }
        if let Some(comment) = &more.comment {
            command.insert("comment", comment.clone());
        }
        let reply = more.operation.run(|| more.run(command))?;
        let (id, documents) = cursor_reply(&reply, "nextBatch")
            .ok_or_else(|| exception::unexpected_value("The getMore reply has no cursor"))?;
        self.id = id;
        self.batch = documents.into();
        Ok(())
    }

    fn decode(&mut self) -> Result<(), Thrown> {
        self.current = None;
        if let Some(document) = &self.document {
            self.current = Some(to_php(document, &self.type_map)?);
        }
        Ok(())
    }

    fn rewind(&mut self) -> Result<(), Thrown> {
        if !self.advanced {
            self.advanced = true;
            self.advance()?;
        }
        if self.index > 0 {
            return Err(exception::logic(
                "Cursors cannot rewind after starting iteration",
            ));
        }
        self.decode()
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.current = None;
        if self.advanced {
            self.index += 1;
        } else {
            self.advanced = true;
        }
        self.advance()?;
        self.decode()
    }
}

impl Drop for State {
    /// Tells the server to close a cursor that still has batches.
    fn drop(&mut self) {
        if self.id != 0
            && let Some(more) = &self.more
        {
            let command =
                bson::doc! { "killCursors": more.collection.as_str(), "cursors": [self.id] };
            // The driver refuses a session for this command. PHP's
            // extension also ignores an error here.
            drop(more.manager.run_plain(&more.database, command, None));
        }
    }
}

/// `MongoDB\Driver\Cursor`: the documents of a query or a command, read from
/// the server in batches. A clone reads the same cursor.
#[derive(Debug, Clone)]
pub struct Cursor {
    #[expect(
        clippy::disallowed_types,
        reason = "the PHP object, its `foreach` iterators and Rust iterators read one server cursor"
    )]
    state: Arc<Mutex<State>>,
}

impl Cursor {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\Cursor";

    /// A cursor whose first batch is `batch`.
    pub(crate) fn new(
        batch: Vec<bson::Document>,
        id: i64,
        more: Option<GetMore>,
        server: Option<Server>,
    ) -> Self {
        #[expect(clippy::disallowed_types, reason = "see `Cursor::state`")]
        Self {
            state: Arc::new(Mutex::new(State {
                batch: batch.into(),
                id,
                more,
                server,
                type_map: TypeMap::default(),
                count: 0,
                document: None,
                current: None,
                index: 0,
                advanced: false,
                done: false,
                failure: None,
            })),
        }
    }

    /// A cursor over these documents, without a server: the answer of a
    /// child class of `MongoDB\Collection` that overrides `find()`.
    pub fn from_documents(documents: &[Value]) -> Result<Self, Thrown> {
        let documents = documents.iter().map(from_php).collect::<Result<_, _>>()?;
        let cursor = Self::new(documents, 0, None, None);
        cursor.prime()?;
        Ok(cursor)
    }

    /// Moves to the first document, as the extension does when it runs a
    /// query (but not a command).
    pub(crate) fn prime(&self) -> Result<(), Thrown> {
        let mut state = self.state()?;
        state.advanced = true;
        state.advance()
    }

    fn state(&self) -> Result<MutexGuard<'_, State>, Thrown> {
        self.state
            .lock()
            .map_err(|_| exception::logic("The cursor is unusable after a panic"))
    }

    /// `setTypeMap($typemap)`: which PHP types the documents that are read
    /// after this have.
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
            step: Step::Start,
        }
    }

    /// `getId()`: the server's cursor id, 0 when the server has no more
    /// batches.
    pub fn id(&self) -> Value {
        Int64::new(self.id_number()).object()
    }

    /// `(int) $cursor->getId()`.
    pub fn id_number(&self) -> i64 {
        self.state().map_or(0, |state| state.id)
    }

    /// `isDead()`: every document has been read, or a read failed.
    pub fn is_dead(&self) -> bool {
        self.state().is_ok_and(|state| state.done)
    }

    /// `getServer()`: the server that has the cursor.
    pub fn server(&self) -> Option<Server> {
        self.state().ok()?.server.clone()
    }

    /// `rewind()`: an error when the cursor is not at its first document any
    /// more.
    pub fn rewind(&self) -> Result<(), Thrown> {
        self.state()?.rewind()
    }

    /// `valid()`: whether there is a current document.
    pub fn valid(&self) -> bool {
        self.state().is_ok_and(|state| state.current.is_some())
    }

    /// `current()`: the current document, `None` after the last one.
    pub fn current(&self) -> Option<Value> {
        self.state().ok()?.current.clone()
    }

    /// `key()`: the position of the current document, from 0.
    pub fn key(&self) -> Option<i64> {
        let state = self.state().ok()?;
        state.current.as_ref().map(|_| state.index)
    }

    /// `next()`: moves to the next document, which can ask the server for a
    /// batch.
    pub fn next(&self) -> Result<(), Thrown> {
        self.state()?.next()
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

/// Where a [`CursorIter`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Start,
    Running,
    End,
}

/// A Rust iterator over a cursor's documents (`rewind()`, then `valid()`,
/// `current()` and `next()`).
#[derive(Debug)]
pub struct CursorIter {
    cursor: Cursor,
    step: Step,
}

impl Iterator for CursorIter {
    type Item = Result<Value, Thrown>;

    fn next(&mut self) -> Option<Self::Item> {
        let moved = match self.step {
            Step::Start => self.cursor.rewind(),
            Step::Running => self.cursor.next(),
            Step::End => return None,
        };
        self.step = Step::Running;
        if let Err(thrown) = moved {
            self.step = Step::End;
            return Some(Err(thrown));
        }
        let current = self.cursor.current();
        if current.is_none() {
            self.step = Step::End;
        }
        current.map(Ok)
    }
}

/// The `\Iterator` `foreach` runs on a cursor object.
struct CursorIterator(Cursor);

impl PhpIterator for CursorIterator {
    fn rewind(&mut self) -> Result<(), Thrown> {
        self.0.rewind()
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(self.0.valid())
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(self.0.current().unwrap_or_default())
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(self.0.key().map_or(Value::Null, Value::Int))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        self.0.next()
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
            "getserver" => Ok(self.server().map_or(Value::Null, Value::new_object)),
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
