//! Upstream: none

use std::fmt::Debug;
#[expect(clippy::disallowed_types, reason = "the type of a subscriber")]
use std::sync::Arc;
use std::sync::Mutex;
use std::{env, mem};

use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::Document;
use php2rs_ext_mongodb::driver::monitoring::{
    CommandFailedEvent, CommandStartedEvent, CommandSubscriber, CommandSucceededEvent,
};
use php2rs_ext_mongodb::driver::{
    BulkWrite, Command, Cursor, Manager, Query, ReadConcern, ReadPreference, Session, WriteConcern,
    WriteResult, has_error_label,
};

const DATABASE: &str = "phplib_test_ext";

fn manager() -> Option<Manager> {
    let uri = env::var("MONGODB_URI").ok().filter(|uri| !uri.is_empty());
    if uri.is_none() {
        eprintln!("skipped, MONGODB_URI is not set");
    }
    Some(Manager::new(Some(&uri?), &PhpArray::new()).unwrap())
}

fn command(document: PhpArray) -> Command {
    Command::new(&Value::Array(document), &PhpArray::new()).unwrap()
}

/// A bulk write of the documents `{_id: 1}`, `{_id: 2}`, ...
fn fill(manager: &Manager, collection: &str, count: i64) {
    let mut bulk = BulkWrite::new(&PhpArray::new()).unwrap();
    bulk.delete(&Value::Array(PhpArray::new()), &PhpArray::new())
        .unwrap();
    for id in 1..=count {
        bulk.insert(&Value::Array(php_array!["_id" => id])).unwrap();
    }
    write(manager, collection, &bulk, &PhpArray::new()).unwrap();
}

fn write(
    manager: &Manager,
    collection: &str,
    bulk: &BulkWrite,
    options: &PhpArray,
) -> Result<WriteResult, Thrown> {
    manager.execute_bulk_write(&format!("{DATABASE}.{collection}"), bulk, options)
}

fn query(manager: &Manager, collection: &str, options: &PhpArray) -> Cursor {
    let query = Query::new(&Value::Array(PhpArray::new()), options).unwrap();
    manager
        .execute_query(
            &format!("{DATABASE}.{collection}"),
            &query,
            &PhpArray::new(),
        )
        .unwrap()
}

fn aggregate(manager: &Manager, collection: &str, cursor: PhpArray) -> Cursor {
    manager
        .execute_command(
            DATABASE,
            &command(php_array![
                "aggregate" => collection,
                "pipeline" => PhpArray::new(),
                "cursor" => StdClass::object(cursor),
            ]),
            &PhpArray::new(),
        )
        .unwrap()
}

/// The position of a cursor: its key, whether it is dead, and whether the
/// server has more batches.
fn position(cursor: &Cursor) -> (Option<i64>, bool, bool) {
    (cursor.key(), cursor.is_dead(), cursor.id_number() != 0)
}

#[track_caller]
fn assert_thrown<T: Debug>(result: Result<T, Thrown>, class: &str, code: i64, message: &str) {
    let thrown = result.unwrap_err();
    assert_eq!(
        (
            format!("MongoDB\\Driver\\Exception\\{class}"),
            code,
            message.to_owned()
        ),
        (
            thrown.class.clone(),
            thrown.code,
            thrown.message.to_string_lossy().into_owned()
        )
    );
}

#[test]
fn empty_cursors() {
    let Some(manager) = manager() else { return };
    fill(&manager, "empty", 0);
    // A query reads the first batch at once, a command does not.
    let cursor = query(&manager, "empty", &PhpArray::new());
    assert_eq!((None, true, false), position(&cursor));
    let cursor = aggregate(&manager, "empty", PhpArray::new());
    assert_eq!((None, false, false), position(&cursor));
    cursor.rewind().unwrap();
    assert_eq!((None, true, false), position(&cursor));
}

#[test]
fn cursor_positions() {
    let Some(manager) = manager() else { return };
    fill(&manager, "positions", 3);
    for (size, more) in [
        (None, [false; 4]),
        (Some(2_i64), [true, true, true, false]),
        (Some(3), [true; 4]),
    ] {
        let options = size.map_or_else(PhpArray::new, |size| php_array!["batchSize" => size]);
        for cursor in [
            query(&manager, "positions", &options),
            aggregate(&manager, "positions", options.clone()),
        ] {
            assert_eq!((None, false, more[0]), position(&cursor));
            cursor.rewind().unwrap();
            assert_eq!((Some(0), false, more[1]), position(&cursor));
            cursor.next().unwrap();
            assert_eq!((Some(1), false, more[2]), position(&cursor));
            cursor.next().unwrap();
            assert_eq!((Some(2), false, more[3]), position(&cursor));
            cursor.next().unwrap();
            assert_eq!((None, true, false), position(&cursor));
            assert_thrown(
                cursor.next(),
                "RuntimeException",
                16,
                "Cannot advance a completed or failed cursor.",
            );
            assert_thrown(
                cursor.rewind(),
                "LogicException",
                0,
                "Cursors cannot rewind after starting iteration",
            );
        }
    }
    // `next()` first goes to the second document.
    let cursor = query(&manager, "positions", &PhpArray::new());
    cursor.next().unwrap();
    assert_eq!(Some(1), cursor.key());
    let server = cursor.server().unwrap();
    assert_ne!(server.host(), "");
}

#[test]
fn cursors_keep_the_limit() {
    let Some(manager) = manager() else { return };
    fill(&manager, "limit", 10);
    for (options, count) in [
        (php_array!["limit" => 7_i64, "batchSize" => 3_i64], 7),
        (php_array!["limit" => -4_i64], 4),
        (php_array!["batchSize" => 2_i64, "singleBatch" => true], 2),
        (php_array!["skip" => 6_i64, "batchSize" => 3_i64], 4),
    ] {
        let cursor = query(&manager, "limit", &options);
        assert_eq!(count, cursor.to_array().unwrap().len(), "{options:?}");
    }
}

#[test]
fn bulk_write_errors() {
    let Some(manager) = manager() else { return };
    fill(&manager, "bulk", 3);
    let insert = |ids: &[i64], options: PhpArray| {
        let mut bulk = BulkWrite::new(&options).unwrap();
        for id in ids {
            bulk.insert(&Value::Array(php_array!["_id" => *id]))
                .unwrap();
        }
        bulk
    };
    let duplicate = |id: i64| {
        format!(
            "E11000 duplicate key error collection: {DATABASE}.bulk index: _id_ dup key: {{ _id: {id} }}"
        )
    };
    let none = PhpArray::new();
    assert_thrown(
        write(&manager, "bulk", &insert(&[1], none.clone()), &none),
        "BulkWriteException",
        11000,
        &duplicate(1),
    );
    assert_thrown(
        write(
            &manager,
            "bulk",
            &insert(&[1, 2], php_array!["ordered" => false]),
            &none,
        ),
        "BulkWriteException",
        11000,
        &format!(
            "Multiple write errors: \"{}\", \"{}\"",
            duplicate(1),
            duplicate(2)
        ),
    );
    assert_thrown(
        write(&manager, "bulk", &insert(&[], none.clone()), &none),
        "InvalidArgumentException",
        22,
        "Cannot do an empty bulk write",
    );
    let concern = |w: Value| WriteConcern::new(&w, None, None).unwrap().object();
    assert_thrown(
        write(
            &manager,
            "bulk",
            &insert(&[7], none.clone()),
            &php_array!["writeConcern" => concern(Value::from("foo"))],
        ),
        "BulkWriteException",
        79,
        "No write concern mode named 'foo' found in replica set configuration",
    );
    // The command fails as a whole.
    let mut bulk = BulkWrite::new(&php_array!["let" => php_array!["A.b" => 1_i64]]).unwrap();
    bulk.delete(&Value::Array(none.clone()), &none).unwrap();
    assert_thrown(
        write(&manager, "bulk", &bulk, &none),
        "BulkWriteException",
        9,
        "Invalid 'let' parameter :: caused by :: 'A.b' starts with an invalid character for a user variable name",
    );
    let session = Value::new_object(manager.start_session(&none).unwrap());
    assert_thrown(
        write(
            &manager,
            "bulk",
            &insert(&[8], none.clone()),
            &php_array!["session" => session, "writeConcern" => concern(Value::Int(0))],
        ),
        "InvalidArgumentException",
        0,
        "Cannot combine \"session\" option with an unacknowledged write concern",
    );
    let mut bulk = BulkWrite::new(&none).unwrap();
    bulk.update(
        &Value::Array(none.clone()),
        &Value::Array(php_array!["$set" => php_array!["a" => 1_i64]]),
        &php_array!["collation" => php_array!["locale" => "fr"]],
    )
    .unwrap();
    assert_thrown(
        write(
            &manager,
            "bulk",
            &bulk,
            &php_array!["writeConcern" => concern(Value::Int(0))],
        ),
        "InvalidArgumentException",
        22,
        "Cannot set collation for unacknowledged writes",
    );
}

#[test]
fn command_errors() {
    let Some(manager) = manager() else { return };
    let run = |document, options: PhpArray| {
        manager.execute_command(DATABASE, &command(document), &options)
    };
    let thrown = run(php_array!["nope" => 1_i64], PhpArray::new()).unwrap_err();
    let result = thrown.property("resultDocument").unwrap();
    let Value::Object(result) = result else {
        panic!("{result:?}")
    };
    assert!(result.property(b"operationTime").is_some());
    assert_thrown::<()>(
        Err(thrown),
        "CommandException",
        59,
        "no such command: 'nope'",
    );
    assert_thrown(
        run(PhpArray::new(), PhpArray::new()),
        "InvalidArgumentException",
        22,
        "Empty command document",
    );
    run(
        php_array!["insert" => "errors", "documents" => PhpArray::list([StdClass::object(PhpArray::new())])],
        PhpArray::new(),
    )
    .unwrap();
    let insert = php_array!["insert" => "errors", "documents" => PhpArray::list([StdClass::object(PhpArray::new())])];
    let concern = php_array!["writeConcern" => WriteConcern::new(&Value::from("foo"), None, None).unwrap().object()];
    // `executeCommand()` leaves the error in the reply.
    run(insert.clone(), concern.clone()).unwrap();
    assert_thrown(
        manager.execute_write_command(DATABASE, &command(insert), &concern),
        "CommandException",
        79,
        "Write Concern error: No write concern mode named 'foo' found in replica set configuration",
    );
    let slow = Query::new(
        &Value::Array(php_array!["$where" => "sleep(500)||true"]),
        &php_array!["maxTimeMS" => 5_i64],
    )
    .unwrap();
    // The server puts "Executor error during find command" in front when
    // the time ends in the executor.
    let thrown = manager
        .execute_query(&format!("{DATABASE}.errors"), &slow, &PhpArray::new())
        .unwrap_err();
    assert_eq!(
        ("MongoDB\\Driver\\Exception\\ExecutionTimeoutException", 50),
        (thrown.class.as_str(), thrown.code)
    );
    assert!(
        thrown
            .message
            .to_string_lossy()
            .ends_with("operation exceeded time limit")
    );
}

#[test]
fn session_states() {
    let Some(manager) = manager() else { return };
    let none = PhpArray::new();
    let session = manager.start_session(&none).unwrap();
    assert_eq!("none", session.transaction_state());
    assert!(session.transaction_options().is_none());
    let state = |result: Result<(), Thrown>, message: &str| {
        assert_thrown(result, "RuntimeException", 53, message);
    };
    state(session.commit_transaction(), "No transaction started");
    state(session.abort_transaction(), "No transaction started");
    session
        .start_transaction(&php_array![
            "readConcern" => ReadConcern::new(Some("majority")).object(),
            "maxCommitTimeMS" => 5_i64,
        ])
        .unwrap();
    assert_eq!("starting", session.transaction_state());
    let options = session.transaction_options().unwrap();
    assert_eq!(3, options.len());
    state(
        session.start_transaction(&none),
        "Transaction already in progress",
    );
    session.commit_transaction().unwrap();
    session.commit_transaction().unwrap();
    state(
        session.abort_transaction(),
        "Cannot call abortTransaction after calling commitTransaction",
    );
    assert_eq!("committed", session.transaction_state());
    session.start_transaction(&none).unwrap();
    session.abort_transaction().unwrap();
    state(
        session.abort_transaction(),
        "Cannot call abortTransaction twice",
    );
    state(
        session.commit_transaction(),
        "Cannot call commitTransaction after calling abortTransaction",
    );
    session.end_session();
    assert_thrown(
        session.start_transaction(&none),
        "LogicException",
        0,
        "Cannot call 'startTransaction', as the session has already been ended.",
    );
    for (options, message) in [
        (
            php_array!["causalConsistency" => true, "snapshot" => true],
            "Only one of \"causalConsistency\" and \"snapshot\" can be enabled",
        ),
        (
            php_array!["defaultTransactionOptions" => 1_i64],
            "Expected \"defaultTransactionOptions\" option to be an array, int given",
        ),
        (
            php_array!["defaultTransactionOptions" => php_array!["maxCommitTimeMS" => -1_i64]],
            "Expected \"maxCommitTimeMS\" option to be >= 0, -1 given",
        ),
        (
            php_array!["defaultTransactionOptions" => php_array!["readConcern" => 1_i64]],
            "Expected \"readConcern\" option to be MongoDB\\Driver\\ReadConcern, int given",
        ),
    ] {
        assert_thrown(
            manager.start_session(&options),
            "InvalidArgumentException",
            0,
            message,
        );
    }
}

#[test]
fn transactions() {
    let Some(manager) = manager() else { return };
    fill(&manager, "transactions", 3);
    let none = PhpArray::new();
    let session = Value::new_object(manager.start_session(&none).unwrap());
    let Value::Object(object) = &session else {
        panic!()
    };
    let typed = object.downcast_ref::<Session>().unwrap();
    let options = php_array!["session" => session.clone()];
    let find = Query::new(
        &Value::Array(none.clone()),
        &php_array!["batchSize" => 2_i64],
    )
    .unwrap();
    let namespace = format!("{DATABASE}.transactions");
    typed.start_transaction(&none).unwrap();
    let mut bulk = BulkWrite::new(&none).unwrap();
    bulk.insert(&Value::Array(php_array!["_id" => 4_i64]))
        .unwrap();
    write(&manager, "transactions", &bulk, &options).unwrap();
    assert_eq!("in_progress", typed.transaction_state());
    let cursor = manager.execute_query(&namespace, &find, &options).unwrap();
    assert_eq!(4, cursor.to_array().unwrap().len());
    let mut secondary = options.clone();
    secondary.insert(
        "readPreference",
        ReadPreference::new("secondary").unwrap().object(),
    );
    assert_thrown(
        manager.execute_query(&namespace, &find, &secondary),
        "RuntimeException",
        16,
        "Read preference in a transaction must be primary",
    );
    // A write outside of the transaction conflicts with it.
    let mut update = BulkWrite::new(&none).unwrap();
    update
        .update(
            &Value::Array(php_array!["_id" => 1_i64]),
            &Value::Array(php_array!["$set" => php_array!["x" => 1_i64]]),
            &none,
        )
        .unwrap();
    write(&manager, "transactions", &update, &none).unwrap();
    let thrown = write(&manager, "transactions", &update, &options).unwrap_err();
    assert_eq!(112, thrown.code);
    assert!(has_error_label(&thrown, "TransientTransactionError"));
    typed.abort_transaction().unwrap();
    assert_eq!(
        3,
        query(&manager, "transactions", &none)
            .to_array()
            .unwrap()
            .len()
    );
}

#[derive(Default)]
struct Recorder(Mutex<Vec<String>>);

impl CommandSubscriber for Recorder {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        self.0.lock().unwrap().push(format!(
            "started {} {}",
            event.command_name(),
            event.database_name()
        ));
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        self.0.lock().unwrap().push(format!(
            "succeeded {} {}",
            event.command_name(),
            event.database_name()
        ));
        Ok(())
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        self.0.lock().unwrap().push(format!(
            "failed {} {}",
            event.command_name(),
            event.error().code
        ));
        Ok(())
    }
}

#[test]
#[expect(clippy::disallowed_types, reason = "the type of a subscriber")]
fn command_events() {
    let Some(manager) = manager() else { return };
    fill(&manager, "events", 3);
    let recorder = Arc::new(Recorder::default());
    manager.add_subscriber(recorder.clone()).unwrap();
    let cursor = query(&manager, "events", &php_array!["batchSize" => 2_i64]);
    cursor.to_array().unwrap();
    drop(query(&manager, "events", &php_array!["batchSize" => 2_i64]));
    let failed = manager.execute_command(
        DATABASE,
        &command(php_array!["nope" => 1_i64]),
        &PhpArray::new(),
    );
    assert!(failed.is_err());
    assert_eq!(
        vec![
            format!("started find {DATABASE}"),
            format!("succeeded find {DATABASE}"),
            format!("started getMore {DATABASE}"),
            format!("succeeded getMore {DATABASE}"),
            format!("started find {DATABASE}"),
            format!("succeeded find {DATABASE}"),
            format!("started killCursors {DATABASE}"),
            format!("succeeded killCursors {DATABASE}"),
            format!("started nope {DATABASE}"),
            "failed nope 59".to_owned(),
        ],
        *recorder.0.lock().unwrap()
    );
}

/// The commands of a subscriber as JSON, without the cluster time.
#[derive(Default)]
struct Documents(Mutex<Vec<String>>);

impl Documents {
    fn add(&self, prefix: &str, document: &Value) {
        let mut document = to_array(document);
        for name in ["$clusterTime", "operationTime"] {
            document.remove(&Key::from(name));
        }
        if document.remove(&Key::from("lsid")).is_some() {
            document.insert(Key::from("lsid"), Value::Bool(true));
        }
        let json = Document::from_php(&Value::Array(document))
            .map(|document| document.to_relaxed_extended_json().replace(' ', ""))
            .unwrap();
        self.0.lock().unwrap().push(format!("{prefix} {json}"));
    }

    fn take(&self) -> Vec<String> {
        mem::take(&mut *self.0.lock().unwrap())
    }
}

impl CommandSubscriber for Documents {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        self.add(">", &event.command()?);
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        self.add("<", &event.reply()?);
        Ok(())
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        self.add("!", &event.reply()?);
        Ok(())
    }
}

/// Recorded with ext-mongodb 2.6.0.
#[test]
#[expect(clippy::disallowed_types, reason = "the type of a subscriber")]
fn unacknowledged_writes() {
    let Some(manager) = manager() else { return };
    let recorder = Arc::new(Documents::default());
    manager.add_subscriber(recorder.clone()).unwrap();
    let options = php_array!["writeConcern" => WriteConcern::new(&Value::Int(0), None, None).unwrap().object()];
    // The server refuses the command, and nobody hears of it.
    let nonsense = command(php_array!["nonsense" => 1_i64]);
    let cursor = manager
        .execute_write_command(DATABASE, &nonsense, &options)
        .unwrap();
    assert_eq!(1, cursor.to_array().unwrap().len());
    let events = recorder.take();
    assert_eq!(2, events.len());
    assert!(events[0].contains(r#""writeConcern":{"w":0}"#));
    assert!(!events[0].contains("lsid"));
    assert_eq!(r#"< {"ok":1}"#, events[1]);
    let mut bulk = BulkWrite::new(&PhpArray::new()).unwrap();
    for _ in 0..2 {
        bulk.insert(&Value::Array(php_array!["_id" => 7_i64]))
            .unwrap();
    }
    let result = write(&manager, "unacknowledged", &bulk, &options).unwrap();
    assert!(!result.is_acknowledged());
    let events = recorder.take();
    assert_eq!(2, events.len());
    assert_eq!(r#"< {"ok":1}"#, events[1]);

    let session = manager.start_session(&PhpArray::new()).unwrap();
    let mut with_session = options;
    with_session.insert(Key::from("session"), Value::new_object(session));
    assert_thrown(
        manager.execute_write_command(DATABASE, &nonsense, &with_session),
        "InvalidArgumentException",
        0,
        "Cannot combine \"session\" option with an unacknowledged write concern",
    );
}

/// Recorded with ext-mongodb 2.6.0: a URI with one host and without
/// `replicaSet` uses that server directly.
#[test]
#[expect(clippy::disallowed_types, reason = "the type of a subscriber")]
fn read_preference_of_a_single_server() {
    let Some(manager) = manager() else { return };
    let uri = env::var("MONGODB_URI").unwrap();
    if uri.contains("replicaSet") || uri.contains(',') {
        return;
    }
    let recorder = Arc::new(Documents::default());
    manager.add_subscriber(recorder.clone()).unwrap();
    let ping = command(php_array!["ping" => 1_i64]);
    for (mode, sent) in [
        ("primary", "primaryPreferred"),
        ("primaryPreferred", "primaryPreferred"),
        ("secondaryPreferred", "secondaryPreferred"),
        ("nearest", "nearest"),
    ] {
        let preference = ReadPreference::new(mode).unwrap();
        let options = php_array!["readPreference" => preference.object()];
        manager
            .execute_read_command(DATABASE, &ping, &options)
            .unwrap();
        let events = recorder.take();
        assert!(
            events[0].contains(&format!(r#""$readPreference":{{"mode":"{sent}"}}"#)),
            "{events:?}"
        );
    }
}

#[test]
fn server_selection() {
    let Some(manager) = manager() else { return };
    assert!(manager.servers().unwrap().is_empty());
    let server = manager.select_server(None).unwrap();
    assert_eq!(1, manager.servers().unwrap().len());
    let (oldest, newest) = server.wire_versions().unwrap();
    assert!(oldest <= newest && newest >= 9);
    let secondary = ReadPreference::new("secondaryPreferred").unwrap();
    let same = manager.select_server(Some(&secondary)).unwrap();
    assert_eq!(server.port(), same.port());
    fill(server.manager(), "pinned", 3);
    assert_eq!(
        3,
        query(
            server.manager(),
            "pinned",
            &php_array!["batchSize" => 1_i64]
        )
        .to_array()
        .unwrap()
        .len()
    );
}

#[test]
fn read_preferences() {
    let none = PhpArray::new();
    let tags = PhpArray::list([Value::Array(php_array!["a" => "b"])]);
    for (mode, tags, options, message) in [
        (
            "primary",
            Some(&tags),
            none.clone(),
            "tagSets may not be used with primary mode",
        ),
        (
            "secondary",
            Some(&PhpArray::list([Value::Int(1)])),
            none.clone(),
            "tagSets must be an array of zero or more documents",
        ),
        (
            "secondary",
            None,
            php_array!["maxStalenessSeconds" => 10_i64],
            "Expected maxStalenessSeconds to be >= 90, 10 given",
        ),
        (
            "primary",
            None,
            php_array!["maxStalenessSeconds" => 100_i64],
            "maxStalenessSeconds may not be used with primary mode",
        ),
        (
            "primary",
            None,
            php_array!["hedge" => PhpArray::new()],
            "hedge may not be used with primary mode",
        ),
        ("1", None, none, "Invalid mode: '1'"),
    ] {
        assert_thrown(
            ReadPreference::with_options(mode, tags, &options),
            "InvalidArgumentException",
            0,
            message,
        );
    }
    let preference = ReadPreference::with_options(
        "secondary",
        Some(&tags),
        &php_array!["maxStalenessSeconds" => 100_i64],
    )
    .unwrap();
    assert_eq!(100, preference.max_staleness_seconds());
    assert_eq!(1, preference.tag_sets().unwrap().len());
}

/// Recorded with ext-mongodb 2.6.0: another read preference than `primary`
/// stops the reads of a transaction, not its writes.
#[test]
fn read_preference_of_a_transaction() {
    let Ok(uri) = env::var("MONGODB_URI") else {
        return;
    };
    let options = php_array!["readPreference" => "secondary", "readConcernLevel" => "majority"];
    let manager = Manager::new(Some(&uri), &options).unwrap();
    fill(&manager, "transaction_reads", 1);
    let none = PhpArray::new();
    let session = Value::new_object(manager.start_session(&none).unwrap());
    let object = session.as_object().unwrap();
    let typed = object.downcast_ref::<Session>().unwrap();
    let options = php_array!["session" => session.clone()];
    let read = Query::new(&Value::Array(none.clone()), &none).unwrap();
    let namespace = format!("{DATABASE}.transaction_reads");

    typed.start_transaction(&none).unwrap();
    let inherited = typed.transaction_options().unwrap();
    let names: Vec<_> = inherited.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(
        vec![Key::from("readConcern"), Key::from("readPreference")],
        names
    );
    assert_thrown(
        manager.execute_query(&namespace, &read, &options),
        "RuntimeException",
        53,
        "Read preference in a transaction must be primary",
    );
    let mut bulk = BulkWrite::new(&none).unwrap();
    bulk.insert(&Value::Array(php_array!["_id" => 2_i64]))
        .unwrap();
    write(&manager, "transaction_reads", &bulk, &options).unwrap();
    typed.abort_transaction().unwrap();

    let primary = php_array!["readPreference" => ReadPreference::new("primary").unwrap().object()];
    typed.start_transaction(&primary).unwrap();
    let cursor = manager.execute_query(&namespace, &read, &options).unwrap();
    assert_eq!(1, cursor.to_array().unwrap().len());
    typed.abort_transaction().unwrap();
}
