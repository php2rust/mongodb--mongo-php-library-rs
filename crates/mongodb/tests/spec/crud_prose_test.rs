//! The prose tests of the CRUD specification. All but the names' tests need
//! a server from version 8.0, which has the `bulkWrite` command.
//!
//! Upstream: mongodb/mongodb `tests/SpecTests/Crud/Prose3_BulkWriteSplitsOnMaxWriteBatchSizeTest.php` `tests/SpecTests/Crud/Prose4_BulkWriteSplitsOnMaxMessageSizeBytesTest.php` `tests/SpecTests/Crud/Prose5_BulkWriteCollectsWriteConcernErrorsAcrossBatchesTest.php` `tests/SpecTests/Crud/Prose6_BulkWriteHandlesWriteErrorsAcrossBatchesTest.php` `tests/SpecTests/Crud/Prose7_BulkWriteHandlesCursorRequiringGetMoreTest.php` `tests/SpecTests/Crud/Prose8_BulkWriteHandlesCursorRequiringGetMoreWithinTransactionTest.php` `tests/SpecTests/Crud/Prose9_BulkWriteHandlesGetMoreErrorTest.php` `tests/SpecTests/Crud/Prose11_BulkWriteBatchSplitsWhenNamespaceExceedsMessageSizeTest.php` `tests/SpecTests/Crud/Prose12_BulkWriteExceedsMaxMessageSizeBytesTest.php` `tests/SpecTests/Crud/Prose15_BulkWriteUnacknowledgedWriteConcernTest.php` `tests/SpecTests/Crud/Prose17_DatabaseAndCollectionNameValidationTest.php` `tests/SpecTests/Crud/Prose18_TopLevelErrorAfterResultsTest.php` `tests/SpecTests/Crud/Prose19_ClientSideErrorAfterResultsTest.php` `tests/SpecTests/Crud/Prose20_TopLevelErrorAfterWriteErrorsTest.php` `tests/SpecTests/Crud/Prose21_WriteConcernErrorIsNotTopLevelTest.php` `tests/SpecTests/Crud/Prose22_TopLevelErrorHaltsBatchesTest.php` `tests/SpecTests/Crud/Prose23_TopLevelErrorHaltsGetMoresTest.php`

use std::sync::MutexGuard;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::TypeMap;
use php2rs_ext_mongodb::driver::{BulkWriteCommandResult, Session};
use php2rs_mongodb_mongodb::exception::INVALID_ARGUMENT_EXCEPTION;
use php2rs_mongodb_mongodb::{Client, ClientBulkWrite, Collection};

use crate::support::*;

const BULK_WRITE_COMMAND_EXCEPTION: &str = "MongoDB\\Driver\\Exception\\BulkWriteCommandException";
const DRIVER_INVALID_ARGUMENT: &str = "MongoDB\\Driver\\Exception\\InvalidArgumentException";

/// `maxWriteBatchSize`, `maxBsonObjectSize` and `maxMessageSizeBytes` of
/// the servers.
const MAX_WRITE_BATCH_SIZE: i64 = 100_000;
const MAX_BSON_OBJECT_SIZE: usize = 16_777_216;
const MAX_MESSAGE_SIZE_BYTES: usize = 48_000_000;

struct Prose {
    fixture: Functional,
    client: Client,
    collection: Collection,
}

/// A client and an empty collection, or `None` when the server has no
/// `bulkWrite` command.
fn set_up(test: &str, uri_options: &str) -> Option<Prose> {
    let test = format!("CrudProse{test}");
    let fixture = functional(&test)?;
    if fixture.is_older_than(8, 0) {
        return None;
    }
    let client = fixture.client(&ja(uri_options));
    let collection = client
        .get_collection(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap();
    Some(Prose {
        fixture,
        client,
        collection,
    })
}

impl Prose {
    fn bulk_write(&self, options: &str) -> ClientBulkWrite {
        ClientBulkWrite::create_with_collection(&self.collection, &ja(options)).unwrap()
    }

    fn run(&self, bulk: &ClientBulkWrite) -> Result<BulkWriteCommandResult, Thrown> {
        self.client.bulk_write(bulk, &PhpArray::new())
    }

    /// Runs the bulk write: the exception, and the commands with the name.
    #[track_caller]
    fn fails(&self, bulk: &ClientBulkWrite) -> (Thrown, Vec<ObservedCommand>) {
        let mut result = None;
        let commands = observe(|| result = Some(self.run(bulk)));
        let thrown = expect_exception(result.unwrap(), BULK_WRITE_COMMAND_EXCEPTION);
        (thrown, commands)
    }

    /// `configureFailPoint()`: no other test changes the fail point while
    /// the guard lives.
    fn fail(&self, mode: &str, data: &str) -> MutexGuard<'static, ()> {
        let guard = fail_point_lock();
        self.fixture.fail_command(&j(mode), &ja(data));
        guard
    }

    fn drop_collection(&self) {
        self.fixture.drop_collection(&self.fixture.collection);
    }
}

fn repeated(text: &str, times: usize) -> Value {
    Value::from(text.repeat(times))
}

/// Inserts `document` `count` times.
fn insert_many(bulk: &ClientBulkWrite, document: &str, count: i64) {
    let document = j(document);
    for _ in 0..count {
        bulk.insert_one(&document, None).unwrap();
    }
}

/// `['a' => str_repeat('b', $length)]`.
fn long_document(length: usize) -> Value {
    Value::Array(php_array!["a" => repeated("b", length)])
}

/// Upserts a document with a long ID for each letter: the results do not
/// fit in one batch.
fn upsert_long_ids(bulk: &ClientBulkWrite, letters: &[&str]) {
    for letter in letters {
        let id = repeated(letter, MAX_BSON_OBJECT_SIZE / 2);
        bulk.update_one(
            &Value::Array(php_array!["_id" => id]),
            &j("{'$set': {'x': 1}}"),
            &ja("{'upsert': true}"),
        )
        .unwrap();
    }
}

fn named<'a>(commands: &'a [ObservedCommand], name: &str) -> Vec<&'a ObservedCommand> {
    commands
        .iter()
        .filter(|command| command.started.command_name() == name)
        .collect()
}

/// The number of the elements of a field of the command.
#[track_caller]
fn count(command: &ObservedCommand, field: &str) -> usize {
    match command.at(field) {
        Some(Value::Array(array)) => array.len(),
        other => panic!("{field} is {other:?}"),
    }
}

/// The number of the operations in each `bulkWrite` command, which are all
/// of one operation.
#[track_caller]
fn assert_batches(expected: &[usize], commands: &[ObservedCommand]) {
    let commands = named(commands, "bulkWrite");
    let actual: Vec<_> = commands
        .iter()
        .map(|command| count(command, "ops"))
        .collect();
    assert_eq!(expected, actual);
    for command in &commands {
        assert_eq!(
            commands[0].started.operation_id(),
            command.started.operation_id()
        );
    }
}

fn property<'a>(thrown: &'a Thrown, name: &str) -> &'a Value {
    thrown
        .property(name)
        .expect("the property of the exception")
}

#[track_caller]
fn length(thrown: &Thrown, name: &str) -> i64 {
    match property(thrown, name) {
        Value::Array(errors) => i64::try_from(errors.len()).unwrap(),
        other => panic!("{name} is {other:?}"),
    }
}

/// `$e->getPartialResult()`.
#[track_caller]
fn partial_result(thrown: &Thrown) -> &BulkWriteCommandResult {
    property(thrown, "partialResult")
        .as_object()
        .and_then(|result| result.downcast_ref())
        .expect("a partial result")
}

/// `$e->getErrorReply()['code']`.
#[track_caller]
fn assert_error_reply(code: i64, thrown: &Thrown) {
    let reply = property(thrown, "errorReply");
    assert_equals(&Value::Int(code), &get(reply, "code").unwrap());
}

/// Prose tests 3 and 4: at the largest number of writes, and at the largest
/// size. PHP sends two commands for the second one, with up to 48 MB each;
/// here a command has up to 16 MB.
#[test]
fn testSplitOnMaxWriteBatchSize() {
    let Some(prose) = set_up("3", "{}") else {
        return;
    };
    let bulk = prose.bulk_write("{}");
    insert_many(&bulk, "{'a': 'b'}", MAX_WRITE_BATCH_SIZE + 1);
    let commands = observe(|| {
        let result = prose.run(&bulk).unwrap();
        assert_eq!(MAX_WRITE_BATCH_SIZE + 1, result.inserted_count().unwrap());
    });
    assert_batches(&[100_000, 1], &commands);
    prose.drop_collection();

    let bulk = prose.bulk_write("{}");
    let document = long_document(MAX_BSON_OBJECT_SIZE - 500);
    let models = MAX_MESSAGE_SIZE_BYTES / MAX_BSON_OBJECT_SIZE + 1;
    for _ in 0..models {
        bulk.insert_one(&document, None).unwrap();
    }
    let commands = observe(|| {
        let result = prose.run(&bulk).unwrap();
        assert_eq!(i64::try_from(models).ok(), result.inserted_count().ok());
    });
    assert_batches(&vec![1; models], &commands);
    prose.drop_collection();
}

const WRITE_CONCERN_ERROR: &str = "{
    'failCommands': ['bulkWrite'],
    'writeConcernError': {'code': 91, 'errmsg': 'Replication is being shut down'}
}";

#[test]
fn testCollectWriteConcernErrors() {
    let Some(prose) = set_up("5", "{'retryWrites': false}") else {
        return;
    };
    let _guard = prose.fail("{'times': 2}", WRITE_CONCERN_ERROR);
    let bulk = prose.bulk_write("{}");
    insert_many(&bulk, "{'a': 'b'}", MAX_WRITE_BATCH_SIZE + 1);
    let (thrown, commands) = prose.fails(&bulk);
    assert_eq!(2, length(&thrown, "writeConcernErrors"));
    let inserted = partial_result(&thrown).inserted_count();
    assert_eq!(MAX_WRITE_BATCH_SIZE + 1, inserted.unwrap());
    assert_eq!(2, named(&commands, "bulkWrite").len());
    prose.drop_collection();
}

/// Inserts one ID too often: the number of the errors and of the commands.
#[track_caller]
fn write_errors(test: &str, options: &str, errors: i64, batches: usize) {
    let Some(prose) = set_up(test, "{}") else {
        return;
    };
    let document = j("{'_id': 1}");
    prose
        .collection
        .insert_one(&document, &PhpArray::new())
        .unwrap();
    let bulk = prose.bulk_write(options);
    insert_many(&bulk, "{'_id': 1}", MAX_WRITE_BATCH_SIZE + 1);
    let (thrown, commands) = prose.fails(&bulk);
    assert_eq!(errors, length(&thrown, "writeErrors"));
    assert_eq!(batches, named(&commands, "bulkWrite").len());
}

#[test]
fn testOrdered() {
    write_errors("6Ordered", "{'ordered': true}", 1, 1);
}

#[test]
fn testUnordered() {
    write_errors(
        "6Unordered",
        "{'ordered': false}",
        MAX_WRITE_BATCH_SIZE + 1,
        2,
    );
}

/// `$result->getUpdateResults()`: how many.
fn updates(result: &BulkWriteCommandResult) -> usize {
    let updates = result.update_results().unwrap().unwrap();
    match updates.to_php(&TypeMap::all_arrays()).unwrap() {
        Value::Array(updates) => updates.len(),
        other => panic!("{other:?}"),
    }
}

#[track_caller]
fn assert_two_upserts(result: &BulkWriteCommandResult, commands: &[ObservedCommand]) {
    assert_eq!(2, result.upserted_count().unwrap());
    assert_eq!(2, updates(result));
    assert_eq!(1, named(commands, "getMore").len());
}

#[test]
fn testHandlesCursor() {
    let Some(prose) = set_up("7", "{}") else {
        return;
    };
    let bulk = prose.bulk_write("{'verboseResults': true}");
    upsert_long_ids(&bulk, &["a", "b"]);
    let mut result = None;
    let commands = observe(|| result = Some(prose.run(&bulk)));
    assert_two_upserts(&result.unwrap().unwrap(), &commands);
}

#[test]
fn testHandlesCursorWithinTransaction() {
    let Some(prose) = set_up("8", "{}") else {
        return;
    };
    let bulk = prose.bulk_write("{'verboseResults': true}");
    upsert_long_ids(&bulk, &["a", "b"]);
    let session = prose.client.start_session(&PhpArray::new()).unwrap();
    session.start_transaction(&PhpArray::new()).unwrap();
    let session = Value::new_object(session);
    let options = php_array!["session" => session.clone()];
    let mut result = None;
    let commands = observe(|| result = Some(prose.client.bulk_write(&bulk, &options)));
    assert_two_upserts(&result.unwrap().unwrap(), &commands);
    let session: &Session = session.as_object().unwrap().downcast_ref().unwrap();
    session.abort_transaction().unwrap();
}

#[test]
fn testHandlesGetMoreError() {
    let Some(prose) = set_up("9", "{}") else {
        return;
    };
    let _guard = prose.fail(
        "{'times': 1}",
        "{'failCommands': ['getMore'], 'errorCode': 8}",
    );
    let bulk = prose.bulk_write("{'verboseResults': true}");
    upsert_long_ids(&bulk, &["a", "b"]);
    let (thrown, commands) = prose.fails(&bulk);
    assert_error_reply(8, &thrown);
    // The exception has the code of the reply too.
    assert_eq!(8, thrown.code);
    let result = partial_result(&thrown);
    assert_eq!(2, result.upserted_count().unwrap());
    assert_eq!(1, updates(result));
    assert_eq!(1, named(&commands, "getMore").len());
    assert_eq!(1, named(&commands, "killCursors").len());
}

/// `setUp()`: writes to `db.coll` that leave place for one short insert,
/// and their number.
fn fill_message(prose: &Prose) -> (ClientBulkWrite, usize) {
    let bytes = MAX_MESSAGE_SIZE_BYTES - 1122;
    let mut models = bytes / MAX_BSON_OBJECT_SIZE;
    let remainder = bytes % MAX_BSON_OBJECT_SIZE;
    // The names of the test, as their lengths count.
    let collection = prose
        .client
        .get_collection("db", "coll", &PhpArray::new())
        .unwrap();
    let bulk = ClientBulkWrite::create_with_collection(&collection, &PhpArray::new()).unwrap();
    for _ in 0..models {
        let document = long_document(MAX_BSON_OBJECT_SIZE - 57);
        bulk.insert_one(&document, None).unwrap();
    }
    if remainder >= 217 {
        models += 1;
        bulk.insert_one(&long_document(remainder - 57), None)
            .unwrap();
    }
    (bulk, models)
}

#[track_caller]
fn assert_namespace(expected: &str, command: &ObservedCommand) {
    assert_eq!(1, count(command, "nsInfo"));
    let namespace = command.at("nsInfo.0.ns").unwrap();
    assert_equals(&Value::from(expected), &namespace);
}

#[test]
fn testNoBatchSplittingRequired() {
    let Some(prose) = set_up("11NoSplit", "{}") else {
        return;
    };
    let (bulk, models) = fill_message(&prose);
    insert_many(&bulk, "{'a': 'b'}", 1);
    let commands = observe(|| {
        let result = prose.run(&bulk).unwrap();
        assert_eq!(i64::try_from(models + 1).ok(), result.inserted_count().ok());
    });
    // PHP: one command.
    assert_batches(&[1, 1, 2], &commands);
    for command in named(&commands, "bulkWrite") {
        assert_namespace("db.coll", command);
    }
}

#[test]
fn testBatchSplittingRequired() {
    let Some(prose) = set_up("11Split", "{}") else {
        return;
    };
    let (bulk, models) = fill_message(&prose);
    let name = "c".repeat(200);
    let second = prose
        .client
        .get_collection("db", &name, &PhpArray::new())
        .unwrap();
    insert_many(&bulk.with_collection(&second).unwrap(), "{'a': 'b'}", 1);
    let commands = observe(|| {
        let result = prose.run(&bulk).unwrap();
        assert_eq!(i64::try_from(models + 1).ok(), result.inserted_count().ok());
    });
    // PHP: two commands, the second one with the short insert.
    assert_batches(&[1, 1, 2], &commands);
    let commands = named(&commands, "bulkWrite");
    assert_namespace("db.coll", commands[0]);
    assert_equals(
        &Value::from(format!("db.{name}")),
        &commands[2].at("nsInfo.1.ns").unwrap(),
    );
}

#[test]
fn testDocumentTooLarge() {
    let Some(prose) = set_up("12Document", "{}") else {
        return;
    };
    let bulk = prose.bulk_write("{}");
    bulk.insert_one(&long_document(MAX_MESSAGE_SIZE_BYTES), None)
        .unwrap();
    expect_exception_message(
        prose.run(&bulk),
        DRIVER_INVALID_ARGUMENT,
        "unable to send document",
    );
}

#[test]
fn testNamespaceTooLarge() {
    let Some(prose) = set_up("12Namespace", "{}") else {
        return;
    };
    let name = "c".repeat(MAX_MESSAGE_SIZE_BYTES);
    let collection = prose
        .client
        .get_collection(&prose.fixture.database, &name, &PhpArray::new())
        .unwrap();
    let bulk = ClientBulkWrite::create_with_collection(&collection, &PhpArray::new()).unwrap();
    insert_many(&bulk, "{'a': 'b'}", 1);
    expect_exception_message(
        prose.run(&bulk),
        DRIVER_INVALID_ARGUMENT,
        "unable to send document",
    );
}

#[test]
fn testUnacknowledgedWriteConcern() {
    let Some(prose) = set_up("15", "{}") else {
        return;
    };
    // Works around SERVER-95537.
    prose.fixture.create_collection(&PhpArray::new());
    let bulk = prose.bulk_write("{'ordered': false}");
    let models = MAX_MESSAGE_SIZE_BYTES / MAX_BSON_OBJECT_SIZE + 1;
    let document = long_document(MAX_BSON_OBJECT_SIZE - 500);
    for _ in 0..models {
        bulk.insert_one(&document, None).unwrap();
    }
    let commands = observe(|| {
        let result = prose.client.bulk_write(&bulk, &unacknowledged()).unwrap();
        assert!(!result.is_acknowledged());
    });
    // PHP: two commands.
    assert_batches(&vec![1; models], &commands);
    for command in named(&commands, "bulkWrite") {
        assert_equals(&Value::Int(0), &command.at("writeConcern.w").unwrap());
    }
    // The server can still write when the last command returns.
    let expected = i64::try_from(models).unwrap();
    let found = (0..100).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let count = prose.collection.count_documents(&j("[]"), &PhpArray::new());
        count.unwrap() == expected
    });
    assert!(found);
}

/// `$client->getCollection($database, $collection)->insertOne([])`, which
/// throws at one of the calls.
#[track_caller]
fn invalid_name(insert: impl FnOnce(&Client) -> Result<(), Thrown>) {
    // No server is asked.
    let client = Client::new(None, &PhpArray::new(), &PhpArray::new()).unwrap();
    let thrown = insert(&client).unwrap_err();
    assert!(
        is_a(&thrown.class, INVALID_ARGUMENT_EXCEPTION),
        "{}",
        thrown.class
    );
}

fn insert_through_database(
    client: &Client,
    database: &str,
    collection: &str,
) -> Result<(), Thrown> {
    let none = PhpArray::new();
    client
        .get_database(database, &none)?
        .get_collection(collection, &none)?
        .insert_one(&j("[]"), &none)
        .map(drop)
}

fn insert_in_bulk(client: &Client, database: &str, collection: &str) -> Result<(), Thrown> {
    let collection = client.get_collection(database, collection, &PhpArray::new())?;
    ClientBulkWrite::create_with_collection(&collection, &PhpArray::new())?
        .insert_one(&j("[]"), None)
        .map(drop)
}

#[test]
fn testDotInDatabaseNameViaGetDatabase() {
    invalid_name(|client| insert_through_database(client, "foo.bar", "coll"));
}

#[test]
fn testDotInDatabaseNameViaGetCollection() {
    invalid_name(|client| {
        client
            .get_collection("foo.bar", "coll", &PhpArray::new())?
            .insert_one(&j("[]"), &PhpArray::new())
            .map(drop)
    });
}

#[test]
fn testNulByteInDatabaseName() {
    invalid_name(|client| insert_through_database(client, "foo\0bar", "coll"));
}

#[test]
fn testNulByteInCollectionName() {
    invalid_name(|client| insert_through_database(client, "db", "foo\0bar"));
}

#[test]
fn testNulByteInBulkWriteDatabaseName() {
    invalid_name(|client| insert_in_bulk(client, "foo\0bar", "coll"));
}

#[test]
fn testNulByteInBulkWriteCollectionName() {
    invalid_name(|client| insert_in_bulk(client, "db", "foo\0bar"));
}

const SECOND_COMMAND_FAILS: (&str, &str) = (
    "{'skip': 1}",
    "{'failCommands': ['bulkWrite'], 'errorCode': 8}",
);

#[test]
fn testTopLevelErrorAfterResults() {
    let Some(prose) = set_up("18", "{'retryWrites': false}") else {
        return;
    };
    let _guard = prose.fail(SECOND_COMMAND_FAILS.0, SECOND_COMMAND_FAILS.1);
    let bulk = prose.bulk_write("{}");
    insert_many(&bulk, "{'a': 'b'}", MAX_WRITE_BATCH_SIZE + 1);
    let (thrown, _) = prose.fails(&bulk);
    prose.fixture.disable_fail_point();
    assert_error_reply(8, &thrown);
    let inserted = partial_result(&thrown).inserted_count();
    assert_eq!(MAX_WRITE_BATCH_SIZE, inserted.unwrap());
    prose.drop_collection();
}

#[test]
fn testClientSideErrorAfterResults() {
    let Some(prose) = set_up("19", "{'retryWrites': false}") else {
        return;
    };
    let bulk = prose.bulk_write("{}");
    insert_many(&bulk, "{'a': 'b'}", MAX_WRITE_BATCH_SIZE);
    bulk.replace_one(
        &j("[]"),
        &long_document(MAX_MESSAGE_SIZE_BYTES),
        &PhpArray::new(),
    )
    .unwrap();
    let (thrown, _) = prose.fails(&bulk);
    let message =
        "unable to send document at index 0. Sending would exceed maxMessageSizeBytes=48000000";
    assert_eq!(
        format!("Bulk write failed due to previous {DRIVER_INVALID_ARGUMENT}: {message}"),
        thrown.message.to_string_lossy()
    );
    let previous = thrown.previous.as_ref().unwrap();
    assert_eq!(DRIVER_INVALID_ARGUMENT, previous.class);
    assert_eq!(message, previous.message.to_string_lossy());
    let inserted = partial_result(&thrown).inserted_count();
    assert_eq!(MAX_WRITE_BATCH_SIZE, inserted.unwrap());
    prose.drop_collection();
}

#[test]
fn testTopLevelErrorAfterWriteErrors() {
    let Some(prose) = set_up("20", "{'retryWrites': false}") else {
        return;
    };
    let _guard = prose.fail(SECOND_COMMAND_FAILS.0, SECOND_COMMAND_FAILS.1);
    let bulk = prose.bulk_write("{'ordered': false}");
    insert_many(&bulk, "{'_id': 1}", MAX_WRITE_BATCH_SIZE + 1);
    let (thrown, _) = prose.fails(&bulk);
    prose.fixture.disable_fail_point();
    assert_error_reply(8, &thrown);
    assert!(length(&thrown, "writeErrors") > 0);
    assert_eq!(1, partial_result(&thrown).inserted_count().unwrap());
}

#[test]
fn testWriteConcernErrorIsNotTopLevel() {
    let Some(prose) = set_up("21", "{'retryWrites': false}") else {
        return;
    };
    let _guard = prose.fail("{'times': 2}", WRITE_CONCERN_ERROR);
    let bulk = prose.bulk_write("{}");
    insert_many(&bulk, "{'a': 'b'}", MAX_WRITE_BATCH_SIZE + 1);
    let (thrown, _) = prose.fails(&bulk);
    assert_eq!(2, length(&thrown, "writeConcernErrors"));
    assert_eq!(0, length(&thrown, "writeErrors"));
    assert!(property(&thrown, "errorReply").is_null());
    assert!(thrown.previous.is_none());
    assert_eq!(0, thrown.code);
    let inserted = partial_result(&thrown).inserted_count();
    assert_eq!(MAX_WRITE_BATCH_SIZE + 1, inserted.unwrap());
    prose.drop_collection();
}

#[test]
fn testTopLevelErrorHaltsBatches() {
    for ordered in ["{'ordered': true}", "{'ordered': false}"] {
        let Some(prose) = set_up("22", "{}") else {
            return;
        };
        let _guard = prose.fail(
            "{'times': 1}",
            "{'failCommands': ['bulkWrite'], 'errorCode': 2}",
        );
        let bulk = prose.bulk_write(ordered);
        insert_many(&bulk, "{'a': 'b'}", MAX_WRITE_BATCH_SIZE + 1);
        let (thrown, commands) = prose.fails(&bulk);
        assert_error_reply(2, &thrown);
        assert!(property(&thrown, "partialResult").is_null());
        assert_eq!(1, named(&commands, "bulkWrite").len());
    }
}

#[test]
fn testTopLevelErrorHaltsGetMores() {
    for options in [
        "{'ordered': true, 'verboseResults': true}",
        "{'ordered': false, 'verboseResults': true}",
    ] {
        let Some(prose) = set_up("23", "{}") else {
            return;
        };
        let _guard = prose.fail(
            "{'times': 1}",
            "{'failCommands': ['getMore'], 'errorCode': 2}",
        );
        let bulk = prose.bulk_write(options);
        upsert_long_ids(&bulk, &["a", "b", "c"]);
        let (thrown, commands) = prose.fails(&bulk);
        assert_error_reply(2, &thrown);
        partial_result(&thrown);
        assert_eq!(1, named(&commands, "getMore").len());
        assert_eq!(1, named(&commands, "killCursors").len());
    }
}
