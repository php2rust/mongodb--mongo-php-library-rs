//! `MongoDB\ChangeStream`: the iterator that `watch()` returns.
//!
//! Upstream: mongodb/mongodb src/ChangeStream.php

use std::fmt;

use php2rs_compatibility_tools::value::iteration::PhpIterator;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_ext_mongodb::bson::TypeMap;
use php2rs_ext_mongodb::driver::has_error_label;
use php2rs_ext_mongodb::exception::{CONNECTION_EXCEPTION, RUNTIME_EXCEPTION, SERVER_EXCEPTION};

use crate::codec::DocumentCodecObject;
use crate::exception;
use crate::functions::server_supports_feature;
use crate::model::ChangeStreamIterator;

/// Makes a new iterator from the last resume token, and whether the
/// change stream gave a document.
pub type ResumeCallable =
    Box<dyn FnMut(Option<Value>, bool) -> Result<ChangeStreamIterator, Thrown> + Send>;

/// The errors after which a server before MongoDB 4.4 can resume.
const RESUMABLE_ERROR_CODES: [i64; 17] = [
    6,      // HostUnreachable
    7,      // HostNotFound
    89,     // NetworkTimeout
    91,     // ShutdownInProgress
    189,    // PrimarySteppedDown
    262,    // ExceededTimeLimit
    9001,   // SocketException
    10_107, // NotPrimary
    11_600, // InterruptedAtShutdown
    11_602, // InterruptedDueToReplStateChange
    13_435, // NotPrimaryNoSecondaryOk
    13_436, // NotPrimaryOrSecondary
    63,     // StaleShardVersion
    150,    // StaleEpoch
    13_388, // StaleConfig
    234,    // RetryChangeStream
    133,    // FailedToSatisfyReadPreference
];

const CURSOR_NOT_FOUND: i64 = 43;
const WIRE_VERSION_FOR_RESUMABLE_CHANGE_STREAM_ERROR: i64 = 9;

/// `MongoDB\ChangeStream`: the iterator that `watch()` returns.
pub struct ChangeStream {
    iterator: ChangeStreamIterator,
    resume_callable: Option<ResumeCallable>,
    codec: Option<DocumentCodecObject>,
    key: i64,
    has_advanced: bool,
}

impl fmt::Debug for ChangeStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChangeStream")
            .field("iterator", &self.iterator)
            .field("key", &self.key)
            .field("has_advanced", &self.has_advanced)
            .finish_non_exhaustive()
    }
}

impl ChangeStream {
    /// `ChangeStream::CURSOR_NOT_FOUND`.
    pub const CURSOR_NOT_FOUND: i64 = CURSOR_NOT_FOUND;

    /// `new ChangeStream($iterator, $resumeCallable, $codec)`.
    pub fn new(
        iterator: ChangeStreamIterator,
        resume_callable: ResumeCallable,
        codec: Option<DocumentCodecObject>,
    ) -> Result<Self, Thrown> {
        let stream = Self {
            iterator,
            resume_callable: Some(resume_callable),
            codec,
            key: 0,
            has_advanced: false,
        };
        stream.set_codec_type_map()?;
        Ok(stream)
    }

    fn set_codec_type_map(&self) -> Result<(), Thrown> {
        if self.codec.is_some() {
            self.iterator.inner().set_parsed_type_map(TypeMap::bson())?;
        }
        Ok(())
    }

    /// `current()`.
    pub fn current(&self) -> Result<Option<Value>, Thrown> {
        match (self.iterator.current(), &self.codec) {
            (Some(document), Some(codec)) => codec.decode(&document).map(Some),
            (document, _) => Ok(document),
        }
    }

    /// `getCursorId()`.
    pub fn cursor_id(&self) -> Value {
        self.iterator.inner().id()
    }

    /// `getResumeToken()`.
    pub const fn resume_token(&self) -> Option<&Value> {
        self.iterator.resume_token()
    }

    /// `key()`.
    pub fn key(&self) -> Option<i64> {
        self.valid().then_some(self.key)
    }

    /// `next()`: resumes the change stream after an error that passes.
    #[expect(
        clippy::should_implement_trait,
        reason = "the PHP method, which gives no item"
    )]
    pub fn next(&mut self) -> Result<(), Thrown> {
        let result = self
            .iterator
            .next()
            .map(|()| self.on_iteration(self.has_advanced));
        result.or_else(|thrown| self.resume_or_throw(thrown))
    }

    /// `rewind()`.
    pub fn rewind(&mut self) -> Result<(), Thrown> {
        let result = self.iterator.rewind().map(|()| self.on_iteration(false));
        result.or_else(|thrown| self.resume_or_throw(thrown))
    }

    /// `valid()`.
    pub const fn valid(&self) -> bool {
        self.iterator.valid()
    }

    /// The iterator that the change stream uses now.
    pub const fn iterator(&self) -> &ChangeStreamIterator {
        &self.iterator
    }

    /// Whether the change stream can resume: until its cursor is closed.
    pub const fn is_resumable(&self) -> bool {
        self.resume_callable.is_some()
    }

    fn is_resumable_error(&self, thrown: &Thrown) -> Result<bool, Thrown> {
        if exception::is_a(&thrown.class, CONNECTION_EXCEPTION) {
            return Ok(true);
        }
        if !exception::is_a(&thrown.class, SERVER_EXCEPTION) {
            return Ok(false);
        }
        if thrown.code == CURSOR_NOT_FOUND {
            return Ok(true);
        }
        if let Some(server) = self.iterator.server()
            && server_supports_feature(server, WIRE_VERSION_FOR_RESUMABLE_CHANGE_STREAM_ERROR)?
        {
            return Ok(has_error_label(thrown, "ResumableChangeStreamError"));
        }
        Ok(RESUMABLE_ERROR_CODES.contains(&thrown.code))
    }

    /// `onIteration()`: a closed cursor cannot resume.
    fn on_iteration(&mut self, increment_key: bool) {
        if self.iterator.inner().id_number() == 0 {
            self.resume_callable = None;
        }
        if self.iterator.valid() {
            if increment_key {
                self.key += 1;
            }
            self.has_advanced = true;
        }
    }

    fn resume(&mut self) -> Result<(), Thrown> {
        let token = self.resume_token().cloned();
        let Some(resume) = &mut self.resume_callable else {
            return Err(exception::bad_method_call(
                "Cannot resume a closed change stream.",
            ));
        };
        self.iterator = resume(token, self.has_advanced)?;
        self.iterator.rewind()?;
        self.set_codec_type_map()?;
        self.on_iteration(self.has_advanced);
        Ok(())
    }

    fn resume_or_throw(&mut self, thrown: Thrown) -> Result<(), Thrown> {
        if exception::is_a(&thrown.class, RUNTIME_EXCEPTION) && self.is_resumable_error(&thrown)? {
            return self.resume();
        }
        Err(thrown)
    }
}

impl PhpIterator for ChangeStream {
    fn rewind(&mut self) -> Result<(), Thrown> {
        Self::rewind(self)
    }

    fn valid(&mut self) -> Result<bool, Thrown> {
        Ok(Self::valid(self))
    }

    fn current(&mut self) -> Result<Value, Thrown> {
        Ok(Self::current(self)?.unwrap_or_default())
    }

    fn key(&mut self) -> Result<Value, Thrown> {
        Ok(Self::key(self).map_or(Value::Null, Value::Int))
    }

    fn next(&mut self) -> Result<(), Thrown> {
        Self::next(self)
    }
}
