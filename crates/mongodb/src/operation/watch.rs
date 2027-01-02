//! `MongoDB\Operation\Watch`: an `aggregate` command with a
//! `$changeStream` stage.
//!
//! Upstream: mongodb/mongodb src/Operation/Watch.php

#![expect(
    clippy::disallowed_types,
    reason = "the driver keeps the subscriber while the aggregation runs"
)]

use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::Timestamp;
use php2rs_ext_mongodb::driver::monitoring::{
    CommandStartedEvent, CommandSubscriber, CommandSucceededEvent, Subscriber,
};
use php2rs_ext_mongodb::driver::{Manager, ReadPreference};
use php2rs_ext_mongodb::exception::RUNTIME_EXCEPTION;

use super::{Aggregate, Check, codec, intersect};
use crate::codec::DocumentCodecObject;
use crate::functions::{option, select_server};
use crate::model::ChangeStreamIterator;
use crate::model::change_stream_iterator::{reply_batch, with_subscriber};
use crate::{ChangeStream, exception};

/// What the reply of the aggregation gives.
#[derive(Debug, Default)]
struct Reply {
    first_batch_size: usize,
    post_batch_resume_token: Option<Value>,
    operation_time: Option<Value>,
    /// Whether the operation time is needed for a resume without a token.
    capture_operation_time: bool,
}

/// The operation as a `CommandSubscriber`.
#[derive(Debug, Default)]
struct ReplySubscriber(Mutex<Reply>);

impl ReplySubscriber {
    fn state(&self) -> Result<MutexGuard<'_, Reply>, Thrown> {
        self.0
            .lock()
            .map_err(|_| exception::runtime("The operation is unusable after a panic"))
    }
}

fn is_timestamp(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.downcast_ref::<Timestamp>().is_some())
}

impl CommandSubscriber for ReplySubscriber {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        if event.command_name() == "aggregate" {
            let mut state = self.state()?;
            state.first_batch_size = 0;
            state.post_batch_resume_token = None;
        }
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        if event.command_name() != "aggregate" {
            return Ok(());
        }
        let reply = event.reply()?;
        let batch = reply_batch(&reply, "firstBatch").ok_or_else(|| {
            exception::unexpected_value(
                "aggregate command did not return a \"cursor.firstBatch\" array",
            )
        })?;
        let mut state = self.state()?;
        state.first_batch_size = batch.size;
        if batch.resume_token.is_some() {
            state.post_batch_resume_token = batch.resume_token;
        }
        if state.capture_operation_time
            && state.first_batch_size == 0
            && state.post_batch_resume_token.is_none()
            && let Some(time) = reply
                .as_object()
                .and_then(|reply| reply.property(b"operationTime"))
                .filter(is_timestamp)
        {
            state.operation_time = Some(time);
        }
        drop(state);
        Ok(())
    }
}

/// `MongoDB\Operation\Watch`: an `aggregate` command with a `$changeStream`
/// stage.
#[derive(Debug, Clone)]
pub struct Watch {
    manager: Manager,
    database_name: String,
    collection_name: Option<String>,
    pipeline: PhpArray,
    aggregate_options: PhpArray,
    change_stream_options: PhpArray,
    codec: Option<DocumentCodecObject>,
    has_resumed: bool,
    reply: Arc<ReplySubscriber>,
}

impl Watch {
    /// `Watch::FULL_DOCUMENT_UPDATE_LOOKUP`.
    pub const FULL_DOCUMENT_UPDATE_LOOKUP: &'static str = "updateLookup";
    /// `Watch::FULL_DOCUMENT_WHEN_AVAILABLE`.
    pub const FULL_DOCUMENT_WHEN_AVAILABLE: &'static str = "whenAvailable";
    /// `Watch::FULL_DOCUMENT_REQUIRED`.
    pub const FULL_DOCUMENT_REQUIRED: &'static str = "required";
    /// `Watch::FULL_DOCUMENT_BEFORE_CHANGE_OFF`.
    pub const FULL_DOCUMENT_BEFORE_CHANGE_OFF: &'static str = "off";
    /// `Watch::FULL_DOCUMENT_BEFORE_CHANGE_WHEN_AVAILABLE`.
    pub const FULL_DOCUMENT_BEFORE_CHANGE_WHEN_AVAILABLE: &'static str = "whenAvailable";
    /// `Watch::FULL_DOCUMENT_BEFORE_CHANGE_REQUIRED`.
    pub const FULL_DOCUMENT_BEFORE_CHANGE_REQUIRED: &'static str = "required";

    /// `new Watch($manager, $databaseName, $collectionName, $pipeline,
    /// $options)`: without a collection it watches the database, and
    /// without a database the cluster.
    pub fn new(
        manager: &Manager,
        database_name: Option<&str>,
        collection_name: Option<&str>,
        pipeline: &PhpArray,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        if collection_name.is_some() && database_name.is_none() {
            return Err(exception::invalid_argument(
                "$collectionName should also be null if $databaseName is null",
            ));
        }
        let mut options = options.clone();
        if options.get(&Key::from("readPreference")).is_none() {
            options.insert(
                "readPreference",
                ReadPreference::new(ReadPreference::PRIMARY)?.object(),
            );
        }
        check_options(&options)?;
        if option(&options, "session").is_none() {
            let session_options = PhpArray::from_iter([("causalConsistency", Value::Bool(false))]);
            match manager.start_session(&session_options) {
                Ok(session) => options.insert("session", Value::new_object(session)),
                // A server without sessions.
                Err(thrown) if exception::is_a(&thrown.class, RUNTIME_EXCEPTION) => {}
                Err(thrown) => return Err(thrown),
            }
        }
        let aggregate_options = intersect(
            &options,
            &[
                "batchSize",
                "collation",
                "comment",
                "maxAwaitTimeMS",
                "readConcern",
                "readPreference",
                "session",
                "typeMap",
            ],
        );
        let mut change_stream_options = intersect(
            &options,
            &[
                "fullDocument",
                "fullDocumentBeforeChange",
                "resumeAfter",
                "showExpandedEvents",
                "startAfter",
                "startAtOperationTime",
            ],
        );
        if database_name.is_none() {
            change_stream_options.insert("allChangesForCluster", Value::Bool(true));
        }
        let watch = Self {
            manager: manager.clone(),
            database_name: database_name.unwrap_or("admin").to_owned(),
            collection_name: collection_name.map(str::to_owned),
            pipeline: pipeline.clone(),
            aggregate_options,
            change_stream_options,
            codec: codec(&options).cloned(),
            has_resumed: false,
            reply: Arc::default(),
        };
        // The aggregation checks the pipeline and its own options.
        watch.aggregate()?;
        Ok(watch)
    }

    /// `execute($server)`: `manager` is the pinned manager of a server.
    pub fn execute(&self, manager: &Manager) -> Result<ChangeStream, Thrown> {
        let mut watch = self.clone();
        watch.reply = Arc::default();
        let iterator = watch.change_stream_iterator(manager)?;
        let codec = self.codec.clone();
        ChangeStream::new(
            iterator,
            Box::new(move |token, has_advanced| watch.resume(token, has_advanced)),
            codec,
        )
    }

    /// `createAggregate()`.
    fn aggregate(&self) -> Result<Aggregate, Thrown> {
        let stage = PhpArray::from_iter([(
            "$changeStream",
            StdClass::object(self.change_stream_options.clone()),
        )]);
        // array_unshift() numbers a list again, and keeps names.
        let mut pipeline = PhpArray::list([Value::Array(stage)]);
        let mut position = 0;
        for (key, value) in &self.pipeline {
            let key = if key.as_str().is_some() {
                key.clone()
            } else {
                position += 1;
                Key::Int(position)
            };
            pipeline.insert(key, value.clone());
        }
        Aggregate::new(
            &self.database_name,
            self.collection_name.as_deref(),
            &pipeline,
            &self.aggregate_options,
        )
    }

    fn change_stream_iterator(&self, manager: &Manager) -> Result<ChangeStreamIterator, Thrown> {
        let start_options = ["resumeAfter", "startAfter", "startAtOperationTime"];
        self.reply.state()?.capture_operation_time = !self.has_resumed
            && start_options
                .iter()
                .all(|name| option(&self.change_stream_options, name).is_none());
        let aggregate = self.aggregate()?;
        let subscriber: Subscriber = self.reply.clone();
        let cursor = with_subscriber(subscriber, || aggregate.execute(manager))?;
        let state = self.reply.state()?;
        let token = state.post_batch_resume_token.clone();
        let size = state.first_batch_size;
        drop(state);
        let initial = token
            .clone()
            .filter(|_| size == 0)
            .or_else(|| option(&self.change_stream_options, "startAfter").cloned())
            .or_else(|| option(&self.change_stream_options, "resumeAfter").cloned());
        ChangeStreamIterator::new(cursor.inner().clone(), size, initial, token)
    }

    /// `resume()`: a new aggregation after `resume_token`.
    fn resume(
        &mut self,
        resume_token: Option<Value>,
        has_advanced: bool,
    ) -> Result<ChangeStreamIterator, Thrown> {
        self.has_resumed = true;
        let server = select_server(&self.manager, &self.aggregate_options)?;
        let resume_option =
            if option(&self.change_stream_options, "startAfter").is_some() && !has_advanced {
                "startAfter"
            } else {
                "resumeAfter"
            };
        for name in ["resumeAfter", "startAfter", "startAtOperationTime"] {
            self.change_stream_options.remove(&Key::from(name));
        }
        if let Some(token) = resume_token {
            self.change_stream_options.insert(resume_option, token);
        } else {
            let time = self.reply.state()?.operation_time.clone();
            if let Some(time) = time {
                self.change_stream_options
                    .insert("startAtOperationTime", time);
            }
        }
        self.change_stream_iterator(server.manager())
    }
}

/// The option checks of the constructor.
fn check_options(options: &PhpArray) -> Result<(), Thrown> {
    let check = Check(options);
    check.codec()?;
    check.codec_or_type_map()?;
    if let Some(value) = options.get(&Key::from("fullDocument"))
        && !matches!(value, Value::String(_))
    {
        return Err(exception::invalid_type(
            "\"fullDocument\" option",
            value,
            &["string"],
        ));
    }
    check.string("fullDocumentBeforeChange")?;
    if matches!(options.get(&Key::from("readPreference")), Some(Value::Null)) {
        return Err(exception::invalid_type(
            "\"readPreference\" option",
            &Value::Null,
            &[ReadPreference::CLASS],
        ));
    }
    check.read_preference()?;
    check.document("resumeAfter")?;
    check.document("startAfter")?;
    if let Some(value) = option(options, "startAtOperationTime")
        && !is_timestamp(value)
    {
        return Err(exception::invalid_type(
            "\"startAtOperationTime\" option",
            value,
            &["MongoDB\\BSON\\TimestampInterface"],
        ));
    }
    if let Some(value) = option(options, "showExpandedEvents")
        && !matches!(value, Value::Bool(_))
    {
        return Err(exception::invalid_type(
            "\"showExpandedEvents\" option",
            value,
            &["bool"],
        ));
    }
    Ok(())
}
