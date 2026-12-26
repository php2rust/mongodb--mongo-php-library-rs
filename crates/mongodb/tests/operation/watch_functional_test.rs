//! Upstream: mongodb/mongodb tests/Operation/WatchFunctionalTest.php

use std::sync::MutexGuard;
use std::time::Instant;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::{Document, TypeMap};
use php2rs_ext_mongodb::driver::{Manager, ReadPreference, Server};
use php2rs_mongodb_mongodb::codec::{Decoder, DocumentCodec, DocumentCodecObject, Encoder};
use php2rs_mongodb_mongodb::operation::{InsertOne, Watch};
use php2rs_mongodb_mongodb::{ChangeStream, exception};

use crate::support::*;

const INTERRUPTED: i64 = 11601;
const NOT_PRIMARY: i64 = 10107;

/// The codec of `provideCodecOptions()`.
struct EventCodec;

fn as_document(value: &Value) -> Option<&Document> {
    value.as_object()?.downcast_ref()
}

fn field(value: &Value, name: &str) -> Result<Value, Thrown> {
    let document = as_document(value).ok_or_else(|| exception::invalid_decodable_value(value))?;
    let field = document.get(name)?;
    as_document(&field).map_or_else(
        || Ok(field.clone()),
        |document| document.to_php(&TypeMap::default()),
    )
}

impl Decoder for EventCodec {
    fn can_decode(&self, value: &Value) -> bool {
        as_document(value).is_some()
    }

    fn decode(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(StdClass::object(php_array![
            "id" => field(value, "_id")?,
            "fullDocument" => field(value, "fullDocument")?,
        ]))
    }
}

impl Encoder for EventCodec {
    fn can_encode(&self, _value: &Value) -> bool {
        false
    }

    fn encode(&self, _value: &Value) -> Result<Value, Thrown> {
        Ok(document(PhpArray::new()))
    }
}

impl DocumentCodec for EventCodec {}

/// `provideCodecOptions()`: the options, and the name of the identifier.
fn codec_options() -> [(PhpArray, &'static str); 2] {
    let codec = DocumentCodecObject::new("DocumentCodec@anonymous", EventCodec).object();
    [
        (PhpArray::new(), "_id"),
        (php_array!["codec" => codec], "id"),
    ]
}

struct Watching {
    fixture: Functional,
    /// `$this->getPrimaryServer()`.
    server: Server,
    /// Fail points belong to the server: one test at a time.
    fail_points: Option<MutexGuard<'static, ()>>,
}

fn setup(test: &str) -> Option<Watching> {
    let fixture = functional(&format!("WatchFunctionalTest.{test}"))?;
    fixture.create_collection(&PhpArray::new());
    Some(Watching {
        server: fixture.manager.select_server(None).unwrap(),
        fixture,
        fail_points: None,
    })
}

fn setupfail_points(test: &str) -> Option<Watching> {
    let guard = fail_point_lock();
    let mut watching = setup(test)?;
    watching.fail_points = Some(guard);
    Some(watching)
}

fn default_options() -> PhpArray {
    php_array!["maxAwaitTimeMS" => 500_i64]
}

impl Watching {
    const fn manager(&self) -> &Manager {
        &self.fixture.manager
    }

    fn operation(&self, pipeline: &str, options: &PhpArray) -> Watch {
        let mut options = options.clone();
        options.union(&default_options());
        Watch::new(
            self.manager(),
            Some(&self.fixture.database),
            Some(&self.fixture.collection),
            &ja(pipeline),
            &options,
        )
        .unwrap()
    }

    fn watch(&self, options: &PhpArray) -> ChangeStream {
        self.watch_pipeline("[]", options)
    }

    fn watch_pipeline(&self, pipeline: &str, options: &PhpArray) -> ChangeStream {
        self.operation(pipeline, options)
            .execute(self.server.manager())
            .unwrap()
    }

    fn insert(&self, document: &str) {
        let result = InsertOne::new(
            &self.fixture.database,
            &self.fixture.collection,
            &j(document),
            &Functional::majority(),
        )
        .unwrap()
        .execute(self.manager())
        .unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
    }

    /// `forceChangeStreamResume()`.
    fn force_resume(&self) {
        self.fixture.fail_command(&jv(
            "{'times': 1}",
            &[]),
            &jav(
                "{'failCommands': ['getMore'], 'errorCode': '?0', 'errorLabels': ['ResumableChangeStreamError']}",
                &[Value::Int(NOT_PRIMARY)],
            ),
        );
    }

    /// The change document of the insert of `{_id: id}`.
    fn insert_event(&self, id: i64) -> Value {
        jv(
            "{'operationType': 'insert', 'fullDocument': {'_id': '?0'}, 'ns': {'db': '?1', 'coll': '?2'}, 'documentKey': {'_id': '?0'}}",
            &[
                Value::Int(id),
                Value::from(self.fixture.database.as_str()),
                Value::from(self.fixture.collection.as_str()),
            ],
        )
    }
}

/// `advanceCursorUntilValid()`.
#[track_caller]
fn advance(stream: &mut ChangeStream) {
    stream.next().unwrap();
    assert!(stream.valid());
}

#[track_caller]
fn current(stream: &ChangeStream) -> Value {
    stream.current().unwrap().unwrap()
}

/// The stream has no document.
#[track_caller]
fn assert_invalid(stream: &ChangeStream) {
    assert!(!stream.valid());
    assert_eq!(None, stream.key());
    assert!(stream.current().unwrap().is_none());
}

/// `rewind()` that runs no command.
#[track_caller]
fn rewind(stream: &mut ChangeStream) {
    let commands = observe(|| stream.rewind().unwrap());
    assert!(commands.is_empty(), "a command was executed");
}

/// `getPostBatchResumeTokenFromReply()`.
#[track_caller]
fn reply_token(command: &ObservedCommand) -> Value {
    let reply = command.succeeded.as_ref().unwrap().reply().unwrap();
    get(&reply, "cursor.postBatchResumeToken").unwrap()
}

fn names(commands: &[ObservedCommand]) -> Vec<&str> {
    commands
        .iter()
        .map(|command| command.started.command_name())
        .collect()
}

#[track_caller]
fn assert_token(expected: &Value, stream: &ChangeStream) {
    assert_same_document(expected, stream.resume_token().unwrap());
}

#[test]
fn testGetResumeTokenWithPostBatchResumeToken() {
    for (options, id) in codec_options() {
        let Some(test) = setup("testGetResumeTokenWithPostBatchResumeToken") else {
            return;
        };
        let operation = test.operation("[]", &options);
        let mut stream = None;
        let commands = observe(|| stream = Some(operation.execute(test.server.manager()).unwrap()));
        let mut stream = stream.unwrap();
        assert_eq!(["aggregate"], *names(&commands));
        stream.rewind().unwrap();
        assert!(!stream.valid());
        assert_token(&reply_token(&commands[0]), &stream);
        test.insert("{'x': 1}");
        test.insert("{'x': 2}");
        let commands = observe(|| advance(&mut stream));
        let last = commands.last().unwrap();
        assert_eq!("getMore", last.started.command_name());
        assert_token(&get(&current(&stream), id).unwrap(), &stream);
        stream.next().unwrap();
        assert_token(&reply_token(last), &stream);
    }
}

#[test]
fn testResumeBeforeReceivingAnyResultsIncludesPostBatchResumeToken() {
    let Some(test) = setupfail_points("testResumeBeforeReceivingAnyResults") else {
        return;
    };
    let operation = test.operation("[]", &PhpArray::new());
    let mut stream = None;
    let commands = observe(|| stream = Some(operation.execute(test.server.manager()).unwrap()));
    let mut stream = stream.unwrap();
    assert_eq!(["aggregate"], *names(&commands));
    let token = reply_token(&commands[0]);
    assert!(!stream.valid());
    test.force_resume();
    rewind(&mut stream);
    let commands = observe(|| stream.next().unwrap());
    assert_eq!(["getMore", "aggregate", "killCursors"], *names(&commands));
    assert!(commands[0].failed.is_some());
    assert!(commands[1].succeeded.is_some());
    let resume_after = commands[1].at("pipeline.0.$changeStream.resumeAfter");
    assert_equals(&token, &resume_after.unwrap());
    // The old cursor ends when the change stream resumes.
    assert!(commands[2].succeeded.is_some());
    assert!(!stream.valid());
}

#[test]
fn testRewindMultipleTimesWithResults() {
    let Some(test) = setup("testRewindMultipleTimesWithResults") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    test.insert("{'x': 1}");
    test.insert("{'x': 2}");
    for _ in 0..2 {
        rewind(&mut stream);
        assert_invalid(&stream);
    }
    stream.next().unwrap();
    assert_eq!(Some(0), stream.key());
    current(&stream);
    rewind(&mut stream);
    assert_eq!(Some(0), stream.key());
    current(&stream);
    stream.next().unwrap();
    assert_eq!(Some(1), stream.key());
    current(&stream);
    expect_exception(stream.rewind(), "LogicException");
}

#[test]
fn testRewindMultipleTimesWithNoResults() {
    let Some(test) = setup("testRewindMultipleTimesWithNoResults") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    for _ in 0..2 {
        rewind(&mut stream);
        assert_invalid(&stream);
    }
    stream.next().unwrap();
    assert_invalid(&stream);
    rewind(&mut stream);
    assert_invalid(&stream);
}

#[test]
fn testNoChangeAfterResumeBeforeInsert() {
    let guard = fail_point_lock();
    for (options, _) in codec_options() {
        let Some(test) = setup("testNoChangeAfterResumeBeforeInsert") else {
            return;
        };
        let mut stream = test.watch(&options);
        rewind(&mut stream);
        assert!(!stream.valid());
        test.insert("{'_id': 1, 'x': 'foo'}");
        advance(&mut stream);
        let expected = j("{'fullDocument': {'_id': 1, 'x': 'foo'}}");
        assert_matches_document(&expected, &current(&stream));
        test.force_resume();
        stream.next().unwrap();
        assert!(!stream.valid());
        test.insert("{'_id': 2, 'x': 'bar'}");
        advance(&mut stream);
        let expected = j("{'fullDocument': {'_id': 2, 'x': 'bar'}}");
        assert_matches_document(&expected, &current(&stream));
    }
    drop(guard);
}

#[test]
fn testResumeMultipleTimesInSuccession() {
    let Some(test) = setupfail_points("testResumeMultipleTimesInSuccession") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    test.force_resume();
    rewind(&mut stream);
    assert_invalid(&stream);
    stream.next().unwrap();
    assert_invalid(&stream);
    // A resume does not change the key.
    test.force_resume();
    stream.next().unwrap();
    assert_invalid(&stream);
    test.insert("{'_id': 1}");
    stream.next().unwrap();
    assert_eq!(Some(0), stream.key());
    assert_matches_document(&test.insert_event(1), &current(&stream));
    test.insert("{'_id': 2}");
    test.force_resume();
    stream.next().unwrap();
    assert_eq!(Some(1), stream.key());
    assert_matches_document(&test.insert_event(2), &current(&stream));
    test.insert("{'_id': 3}");
    test.force_resume();
    rewind(&mut stream);
    assert_eq!(Some(1), stream.key());
    assert_matches_document(&test.insert_event(2), &current(&stream));
    stream.next().unwrap();
    assert_eq!(Some(2), stream.key());
    assert_matches_document(&test.insert_event(3), &current(&stream));
    test.insert("{'_id': 4}");
    test.force_resume();
    stream.next().unwrap();
    assert_eq!(Some(3), stream.key());
    assert_matches_document(&test.insert_event(4), &current(&stream));
}

#[test]
fn testKey() {
    let Some(test) = setupfail_points("testKey") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    assert_invalid(&stream);
    rewind(&mut stream);
    assert_invalid(&stream);
    test.insert("{'_id': 1, 'x': 'foo'}");
    advance(&mut stream);
    assert_eq!(Some(0), stream.key());
    for _ in 0..2 {
        stream.next().unwrap();
        assert_invalid(&stream);
    }
    test.force_resume();
    stream.next().unwrap();
    assert_invalid(&stream);
    test.insert("{'_id': 2, 'x': 'bar'}");
    advance(&mut stream);
    assert_eq!(Some(1), stream.key());
}

#[test]
fn testNonEmptyPipeline() {
    let Some(test) = setup("testNonEmptyPipeline") else {
        return;
    };
    let mut stream = test.watch_pipeline("[{'$project': {'foo': [0]}}]", &PhpArray::new());
    test.insert("{'_id': 1}");
    stream.rewind().unwrap();
    assert!(!stream.valid());
    advance(&mut stream);
    let document = current(&stream);
    let expected = jv(
        "{'_id': '?0', 'foo': [0]}",
        &[get(&document, "_id").unwrap()],
    );
    assert_same_document(&expected, &document);
}

#[test]
fn testInitialCursorIsNotClosed() {
    let Some(test) = setup("testInitialCursorIsNotClosed") else {
        return;
    };
    let stream = Watch::new(
        test.manager(),
        Some(&test.fixture.database),
        Some(&test.fixture.collection),
        &PhpArray::new(),
        &PhpArray::new(),
    )
    .unwrap()
    .execute(test.server.manager())
    .unwrap();
    assert_ne!(0, stream.iterator().inner().id_number());
    assert!(!stream.iterator().inner().is_dead());
}

/// The server refuses a change stream without the resume token.
#[track_caller]
fn assert_server_side_error(test: &str, pipeline: &str) {
    let Some(test) = setup(test) else {
        return;
    };
    let mut stream = test.watch_pipeline(pipeline, &PhpArray::new());
    stream.rewind().unwrap();
    test.insert("{'x': 1}");
    expect_exception(stream.next(), "MongoDB\\Driver\\Exception\\ServerException");
}

#[test]
fn testResumeTokenNotFoundServerSideError() {
    assert_server_side_error(
        "testResumeTokenNotFoundServerSideError",
        "[{'$project': {'_id': 0}}]",
    );
}

#[test]
fn testResumeTokenInvalidTypeServerSideError() {
    assert_server_side_error(
        "testResumeTokenInvalidTypeServerSideError",
        "[{'$project': {'_id': {'$literal': 'foo'}}}]",
    );
}

#[test]
fn testMaxAwaitTimeMS() {
    let Some(test) = setup("testMaxAwaitTimeMS") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    let seconds = |stream: &mut ChangeStream, rewind: bool| {
        let start = Instant::now();
        if rewind {
            stream.rewind().unwrap();
        } else {
            stream.next().unwrap();
        }
        start.elapsed().as_secs_f64()
    };
    let (pivot, upper_bound) = (0.45, 0.75);
    // A rewind runs no getMore command, so there is no delay.
    assert!(seconds(&mut stream, true) < pivot);
    assert!(!stream.valid());
    let duration = seconds(&mut stream, false);
    assert!(duration > pivot && duration < upper_bound, "{duration}");
    assert!(!stream.valid());
    test.insert("{'_id': 1}");
    assert!(seconds(&mut stream, false) < pivot);
    assert!(stream.valid());
}

#[test]
fn testRewindExtractsResumeTokenAndNextResumes() {
    let guard = fail_point_lock();
    for (options, id) in codec_options() {
        let Some(test) = setup("testRewindExtractsResumeToken") else {
            return;
        };
        let mut stream = test.watch(&options);
        test.insert("{'_id': 1, 'x': 'foo'}");
        test.insert("{'_id': 2, 'x': 'bar'}");
        test.insert("{'_id': 3, 'x': 'baz'}");
        stream.rewind().unwrap();
        assert!(!stream.valid());
        advance(&mut stream);
        let token = get(&current(&stream), id).unwrap();
        let mut options = options;
        options.insert("resumeAfter", token.clone());
        let mut stream = test.watch(&options);
        assert_token(&token, &stream);
        stream.rewind().unwrap();
        assert_eq!(Some(0), stream.key());
        let expected = j("{'fullDocument': {'_id': 2, 'x': 'bar'}}");
        assert_matches_document(&expected, &current(&stream));
        test.force_resume();
        advance(&mut stream);
        assert_eq!(Some(1), stream.key());
        let expected = j("{'fullDocument': {'_id': 3, 'x': 'baz'}}");
        assert_matches_document(&expected, &current(&stream));
        test.fixture.disable_fail_point();
    }
    drop(guard);
}

/// A new stream with the token of the first event as the option `name`.
#[track_caller]
fn assert_start_option(test: &str, name: &str) {
    for (options, id) in codec_options() {
        let Some(test) = setup(test) else {
            return;
        };
        let mut stream = test.watch(&options);
        stream.rewind().unwrap();
        assert!(!stream.valid());
        test.insert("{'_id': 1, 'x': 'foo'}");
        test.insert("{'_id': 2, 'x': 'bar'}");
        advance(&mut stream);
        let token = get(&current(&stream), id).unwrap();
        let mut options = options;
        options.insert(name, token.clone());
        let mut stream = test.watch(&options);
        assert_token(&token, &stream);
        stream.rewind().unwrap();
        assert!(stream.valid());
        let expected = j("{'fullDocument': {'_id': 2, 'x': 'bar'}}");
        assert_matches_document(&expected, &current(&stream));
    }
}

#[test]
fn testResumeAfterOption() {
    assert_start_option("testResumeAfterOption", "resumeAfter");
}

#[test]
fn testStartAfterOption() {
    assert_start_option("testStartAfterOption", "startAfter");
}

#[test]
fn testTypeMapOption() {
    let inner = || (ja("{'_id': 1, 'x': 'foo'}"), ja("{'_id': 1}"));
    let event = |cast: fn(PhpArray) -> Value| {
        let (document, key) = inner();
        jav(
            "{'operationType': 'insert', 'fullDocument': '?0', 'documentKey': '?1'}",
            &[cast(document), cast(key)],
        )
    };
    let cases = [
        (
            "{'root': 'array', 'document': 'array'}",
            Value::Array(event(Value::Array)),
        ),
        (
            "{'root': 'object', 'document': 'array'}",
            object(event(Value::Array)),
        ),
        (
            "{'root': 'array', 'document': 'stdClass'}",
            Value::Array(event(object)),
        ),
    ];
    for (type_map, expected) in cases {
        let Some(test) = setup("testTypeMapOption") else {
            return;
        };
        let mut stream = test.watch(&php_array!["typeMap" => ja(type_map)]);
        stream.rewind().unwrap();
        assert!(!stream.valid());
        test.insert("{'_id': 1, 'x': 'foo'}");
        advance(&mut stream);
        let actual = current(&stream);
        assert_matches_document(&expected, &actual);
        assert_eq!(expected.debug_type(), actual.debug_type());
        for name in ["fullDocument", "documentKey"] {
            let (expected, actual) = (get(&expected, name), get(&actual, name));
            assert_eq!(
                expected.unwrap().debug_type(),
                actual.unwrap().debug_type(),
                "{name}"
            );
        }
    }
}

#[test]
fn testNextAdvancesKey() {
    let Some(test) = setup("testNextAdvancesKey") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    test.insert("{'x': 1}");
    test.insert("{'x': 2}");
    advance(&mut stream);
    assert_eq!(Some(0), stream.key());
    stream.next().unwrap();
    assert_eq!(Some(1), stream.key());
}

#[test]
fn testResumeTokenNotFoundDoesNotAdvanceKey() {
    let Some(test) = setup("testResumeTokenNotFoundDoesNotAdvanceKey") else {
        return;
    };
    let mut stream = test.watch_pipeline("[{'$project': {'_id': 0}}]", &PhpArray::new());
    for document in ["{'x': 1}", "{'x': 2}", "{'x': 3}"] {
        test.insert(document);
    }
    stream.rewind().unwrap();
    assert_invalid(&stream);
    for _ in 0..2 {
        expect_exception(stream.next(), "MongoDB\\Driver\\Exception\\ServerException");
        assert_invalid(&stream);
    }
}

#[test]
fn testSessionPersistsAfterResume() {
    let Some(test) = setupfail_points("testSessionPersistsAfterResume") else {
        return;
    };
    let operation = test.operation("[]", &PhpArray::new());
    let mut stream = None;
    let commands = observe(|| stream = Some(operation.execute(test.server.manager()).unwrap()));
    let mut stream = stream.unwrap();
    let session = commands[0].at("lsid.id").unwrap();
    stream.rewind().unwrap();
    test.force_resume();
    let commands = observe(|| stream.next().unwrap());
    assert_eq!(["getMore", "aggregate", "killCursors"], *names(&commands));
    // The Rust driver gives a session of its own to `killCursors`.
    for command in &commands[..2] {
        assert_equals(&session, &command.at("lsid.id").unwrap());
    }
}

#[test]
fn testSessionFreed() {
    let Some(test) = setup("testSessionFreed") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    assert!(stream.is_resumable());
    // The change stream ends with its collection.
    test.fixture.drop_collection(&test.fixture.collection);
    advance(&mut stream);
    assert!(!stream.is_resumable());
}

#[test]
fn testResumeRepeatsOriginalPipelineAndOptions() {
    let Some(test) = setupfail_points("testResumeRepeatsOriginalPipeline") else {
        return;
    };
    let operation = test.operation("[]", &PhpArray::new());
    test.force_resume();
    let commands = observe(|| {
        let mut stream = operation.execute(test.server.manager()).unwrap();
        // The first next() resumes the stream.
        stream.next().unwrap();
        stream.next().unwrap();
    });
    let mut aggregates: Vec<Value> = commands
        .iter()
        .filter(|command| command.started.command_name() == "aggregate")
        .map(ObservedCommand::command)
        .collect();
    assert_eq!(2, aggregates.len());
    let resume_options = ["resumeAfter", "startAfter", "startAtOperationTime"];
    let resumes = |command: &Value| {
        resume_options
            .iter()
            .any(|name| get(command, &format!("pipeline.0.$changeStream.{name}")).is_some())
    };
    assert!(!resumes(&aggregates[0]));
    assert!(resumes(&aggregates[1]));
    let comparable = |command: Value| {
        let mut stage = php2rs_compatibility_tools::value::object::to_array(
            &get(&command, "pipeline.0.$changeStream").unwrap(),
        );
        for name in resume_options {
            stage.remove(&Key::from(name));
        }
        let mut command = php2rs_compatibility_tools::value::object::to_array(&command);
        for name in ["lsid", "$clusterTime", "pipeline"] {
            command.remove(&Key::from(name));
        }
        command.insert("stage", Value::Array(stage));
        Value::Array(command)
    };
    let second = comparable(aggregates.pop().unwrap());
    let first = comparable(aggregates.pop().unwrap());
    assert_equals(&first, &second);
}

#[test]
fn testErrorDuringAggregateCommandDoesNotCauseResume() {
    let Some(test) = setupfail_points("testErrorDuringAggregateCommand") else {
        return;
    };
    let operation = test.operation("[]", &PhpArray::new());
    test.fixture.fail_command(
        &j("{'times': 1}"),
        &jav(
            "{'failCommands': ['aggregate'], 'errorCode': '?0'}",
            &[Value::Int(INTERRUPTED)],
        ),
    );
    let commands = observe(|| {
        expect_exception(
            operation.execute(test.server.manager()),
            "MongoDB\\Driver\\Exception\\CommandException",
        );
    });
    assert_eq!(1, commands.len());
}

#[test]
fn testOriginalReadPreferenceIsPreservedOnResume() {
    let Some(test) = setupfail_points("testOriginalReadPreference") else {
        return;
    };
    let preference = ReadPreference::new(ReadPreference::SECONDARY).unwrap();
    let servers = test.manager().servers().unwrap();
    if !servers
        .iter()
        .any(php2rs_ext_mongodb::driver::Server::is_secondary)
    {
        eprintln!("skipped: Secondary is not available");
        return;
    }
    let secondary = test.manager().select_server(Some(&preference)).unwrap();
    let options = php_array!["readPreference" => preference.object()];
    let mut stream = test
        .operation("[]", &options)
        .execute(secondary.manager())
        .unwrap();
    let previous = stream.iterator().inner().id_number();
    test.force_resume();
    stream.next().unwrap();
    assert_ne!(previous, stream.iterator().inner().id_number());
    assert!(stream.iterator().inner().server().unwrap().is_secondary());
}

#[test]
fn testResumeTokenBehaviour() {
    for (options, _) in codec_options() {
        let Some(test) = setup("testResumeTokenBehaviour") else {
            return;
        };
        let operation = test.operation("[]", &options);
        let mut stream = None;
        let commands = observe(|| stream = Some(operation.execute(test.server.manager()).unwrap()));
        let mut stream = stream.unwrap();
        let reply = commands[0].succeeded.as_ref().unwrap().reply().unwrap();
        let operation_time = get(&reply, "operationTime").unwrap();
        test.insert("{'x': 1}");
        advance(&mut stream);
        let token = stream.resume_token().unwrap().clone();
        test.insert("{'x': 2}");
        for name in ["startAfter", "resumeAfter"] {
            let mut options = options.clone();
            options.insert(name, token.clone());
            let stream = test.watch(&options);
            assert_equals(&token, stream.resume_token().unwrap());
        }
        let mut options = options;
        options.insert("startAtOperationTime", operation_time);
        assert!(test.watch(&options).resume_token().is_none());
    }
}

/// The `$changeStream` stage of the resume that `next()` causes.
#[track_caller]
fn resume_stage(test: &Watching, stream: &mut ChangeStream) -> Value {
    test.force_resume();
    let commands = observe(|| stream.next().unwrap());
    commands
        .iter()
        .find(|command| command.started.command_name() == "aggregate")
        .unwrap()
        .at("pipeline.0.$changeStream")
        .unwrap()
}

#[test]
fn testResumingChangeStreamWithoutPreviousResultsIncludesStartAfterOption() {
    let Some(test) = setupfail_points("testResumingWithoutPreviousResults") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    test.insert("{'x': 1}");
    advance(&mut stream);
    let token = stream.resume_token().unwrap().clone();
    let mut stream = test.watch(&php_array!["startAfter" => token]);
    stream.rewind().unwrap();
    let stage = resume_stage(&test, &mut stream);
    assert!(get(&stage, "resumeAfter").is_none());
    assert!(get(&stage, "startAfter").is_some());
}

#[test]
fn testResumingChangeStreamWithPreviousResultsIncludesResumeAfterOption() {
    let Some(test) = setupfail_points("testResumingWithPreviousResults") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    test.insert("{'x': 1}");
    advance(&mut stream);
    let token = stream.resume_token().unwrap().clone();
    let mut stream = test.watch(&php_array!["startAfter" => token]);
    stream.rewind().unwrap();
    test.insert("{'x': 2}");
    advance(&mut stream);
    let stage = resume_stage(&test, &mut stream);
    assert!(get(&stage, "startAfter").is_none());
    assert!(get(&stage, "resumeAfter").is_some());
}

/// The Rust driver has no `socketTimeoutMS` option, so the server closes the
/// connection.
#[test]
fn testNextResumesAfterConnectionException() {
    let Some(test) = setupfail_points("testNextResumesAfterConnection") else {
        return;
    };
    let mut stream = test.watch(&PhpArray::new());
    stream.rewind().unwrap();
    test.fixture.fail_command(
        &j("{'times': 1}"),
        &ja("{'failCommands': ['getMore'], 'closeConnection': true}"),
    );
    let commands = observe(|| stream.next().unwrap());
    assert_eq!(["getMore", "aggregate", "killCursors"], *names(&commands));
}
