//! `MongoDB\Model\ChangeStreamIterator`: the cursor of a change stream
//! with its resume token.
//!
//! Upstream: mongodb/mongodb src/Model/ChangeStreamIterator.php

#![expect(
    clippy::disallowed_types,
    reason = "the driver keeps the subscriber while the iterator reads a batch"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::object::is_instance;
use php2rs_compatibility_tools::value::{Key, Thrown, Value};
use php2rs_ext_mongodb::bson::{Document, SERIALIZABLE, TypeMap};
use php2rs_ext_mongodb::driver::monitoring::{
    CommandStartedEvent, CommandSubscriber, CommandSucceededEvent, Subscriber, add_subscriber,
    remove_subscriber,
};
use php2rs_ext_mongodb::driver::{Cursor, Server};

use crate::exception;
use crate::functions::is_document;

/// The first or the next batch of a reply.
pub struct Batch {
    /// The number of documents.
    pub size: usize,
    /// `$reply->cursor->postBatchResumeToken`, if it is an object.
    pub resume_token: Option<Value>,
}

/// The batch `name` of `reply`; `None` when it is not an array.
pub fn reply_batch(reply: &Value, name: &str) -> Option<Batch> {
    let property = |object: &Value, name: &str| object.as_object()?.property(name.as_bytes());
    let cursor = property(reply, "cursor")?;
    let Some(Value::Array(documents)) = property(&cursor, name) else {
        return None;
    };
    Some(Batch {
        size: documents.len(),
        resume_token: property(&cursor, "postBatchResumeToken")
            .filter(|token| matches!(token, Value::Object(_))),
    })
}

/// Calls `operation` with a global subscriber.
#[expect(
    clippy::needless_pass_by_value,
    reason = "a call gives a new subscriber"
)]
pub fn with_subscriber<T>(
    subscriber: Subscriber,
    operation: impl FnOnce() -> Result<T, Thrown>,
) -> Result<T, Thrown> {
    add_subscriber(Arc::clone(&subscriber));
    let result = operation();
    remove_subscriber(&subscriber);
    result
}

/// The batch that the subscriber counts.
#[derive(Debug, Default)]
struct BatchState {
    position: usize,
    size: usize,
    resume_token: Option<Value>,
}

/// The iterator as a `CommandSubscriber`.
#[derive(Debug, Default)]
struct BatchSubscriber(Mutex<BatchState>);

impl BatchSubscriber {
    fn state(&self) -> Result<MutexGuard<'_, BatchState>, Thrown> {
        self.0
            .lock()
            .map_err(|_| exception::runtime("The change stream is unusable after a panic"))
    }
}

impl CommandSubscriber for BatchSubscriber {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        if event.command_name() == "getMore" {
            *self.state()? = BatchState::default();
        }
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        if event.command_name() != "getMore" {
            return Ok(());
        }
        let batch = reply_batch(&event.reply()?, "nextBatch").ok_or_else(|| {
            exception::unexpected_value(
                "getMore command did not return a \"cursor.nextBatch\" array",
            )
        })?;
        let mut state = self.state()?;
        state.size = batch.size;
        if batch.resume_token.is_some() {
            state.resume_token = batch.resume_token;
        }
        drop(state);
        Ok(())
    }
}

/// `MongoDB\Model\ChangeStreamIterator`: the cursor of a change stream with its
/// resume token.
#[derive(Debug)]
#[expect(clippy::struct_excessive_bools, reason = "the fields of the PHP class")]
pub struct ChangeStreamIterator {
    cursor: Cursor,
    server: Option<Server>,
    batch: Arc<BatchSubscriber>,
    /// The cursor's document and key, as `IteratorIterator` keeps them.
    item: Option<(Value, i64)>,
    is_rewind_nop: bool,
    is_valid: bool,
    resume_token: Option<Value>,
}

impl ChangeStreamIterator {
    /// `new ChangeStreamIterator($cursor, $firstBatchSize,
    /// $initialResumeToken, $postBatchResumeToken)`.
    pub fn new(
        cursor: Cursor,
        first_batch_size: usize,
        initial_resume_token: Option<Value>,
        post_batch_resume_token: Option<Value>,
    ) -> Result<Self, Thrown> {
        if let Some(token) = &initial_resume_token {
            exception::document_argument(
                "MongoDB\\Model\\ChangeStreamIterator::__construct",
                3,
                "initialResumeToken",
                token,
            )?;
            if !is_document(token) {
                return Err(exception::expected_document_type(
                    "$initialResumeToken",
                    token,
                ));
            }
        }
        Ok(Self {
            server: cursor.server(),
            cursor,
            batch: Arc::new(BatchSubscriber(Mutex::new(BatchState {
                position: 0,
                size: first_batch_size,
                resume_token: post_batch_resume_token,
            }))),
            item: None,
            is_rewind_nop: first_batch_size == 0,
            is_valid: false,
            resume_token: initial_resume_token,
        })
    }

    /// `getInnerIterator()`.
    pub const fn inner(&self) -> &Cursor {
        &self.cursor
    }

    /// `getServer()`.
    pub const fn server(&self) -> Option<&Server> {
        self.server.as_ref()
    }

    /// `getResumeToken()`.
    pub const fn resume_token(&self) -> Option<&Value> {
        self.resume_token.as_ref()
    }

    /// `current()`.
    pub fn current(&self) -> Option<Value> {
        let (document, _) = self.item.as_ref().filter(|_| self.is_valid)?;
        Some(document.clone())
    }

    /// `key()`.
    pub fn key(&self) -> Option<i64> {
        self.item
            .as_ref()
            .filter(|_| self.is_valid)
            .map(|(_, key)| *key)
    }

    /// `valid()`.
    pub const fn valid(&self) -> bool {
        self.is_valid
    }

    /// `next()`: at the end of a batch, one `getMore` command.
    #[expect(
        clippy::should_implement_trait,
        reason = "the PHP method, which gives no item"
    )]
    pub fn next(&mut self) -> Result<(), Thrown> {
        let get_more = self.is_at_end_of_batch()?;
        self.item = None;
        if get_more {
            let subscriber: Subscriber = self.batch.clone();
            with_subscriber(subscriber, || self.cursor.next())?;
        } else {
            self.cursor.next()?;
        }
        self.fetch();
        self.on_iteration(!get_more)
    }

    /// `rewind()`: does nothing before the first document when the first
    /// batch is empty, because a `getMore` command can wait.
    pub fn rewind(&mut self) -> Result<(), Thrown> {
        if self.is_rewind_nop {
            return Ok(());
        }
        self.item = None;
        self.cursor.rewind()?;
        self.fetch();
        self.on_iteration(false)
    }

    /// Keeps the cursor's document.
    fn fetch(&mut self) {
        self.item = self
            .cursor
            .current()
            .map(|document| (document, self.cursor.key().unwrap_or(0)));
    }

    fn is_at_end_of_batch(&self) -> Result<bool, Thrown> {
        let state = self.batch.state()?;
        Ok(state.position + 1 >= state.size)
    }

    /// `onIteration()`: the state and the resume token after a move.
    fn on_iteration(&mut self, increment_position: bool) -> Result<(), Thrown> {
        self.is_valid = self.item.is_some();
        if self.is_valid {
            self.is_rewind_nop = false;
            if increment_position {
                self.batch.state()?.position += 1;
            }
        }
        let batch_token = if self.is_at_end_of_batch()? {
            self.batch.state()?.resume_token.clone()
        } else {
            None
        };
        if batch_token.is_some() {
            self.resume_token = batch_token;
        } else if let Some(document) = self.current() {
            match extract_resume_token(&document) {
                Ok(token) => self.resume_token = Some(token),
                Err(thrown) => {
                    if exception::is_a(&thrown.class, exception::RESUME_TOKEN_EXCEPTION) {
                        self.is_valid = false;
                    }
                    return Err(thrown);
                }
            }
        }
        Ok(())
    }
}

/// `extractResumeToken()`: the `_id` of a change document.
fn extract_resume_token(document: &Value) -> Result<Value, Thrown> {
    if !is_document(document) {
        return Err(exception::expected_document_type("$document", document));
    }
    let token = match document {
        Value::Array(document) => document.get(&Key::from("_id")).cloned(),
        Value::Object(object) => {
            if let Some(document) = object.downcast_ref::<Document>() {
                if !document.has("_id") {
                    return Err(exception::resume_token_not_found());
                }
                let token = document.get("_id")?;
                match token
                    .as_object()
                    .and_then(|token| token.downcast_ref::<Document>())
                {
                    Some(token) => Some(token.to_php(&TypeMap::default())?),
                    None => Some(token),
                }
            } else if is_instance(&**object, SERIALIZABLE)
                && let Some(serialized) = object.call_method("bsonSerialize", &[])
            {
                return extract_resume_token(&serialized?);
            } else {
                object.property(b"_id")
            }
        }
        _ => None,
    };
    match token {
        None | Some(Value::Null) => Err(exception::resume_token_not_found()),
        Some(token @ (Value::Array(_) | Value::Object(_))) => Ok(token),
        Some(other) => Err(exception::resume_token_invalid_type(&other)),
    }
}
