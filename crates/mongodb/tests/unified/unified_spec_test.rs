//! MongoDB's shared test files. They have a licence of their own, so they
//! are not in this repository: `scripts/fetch-upstream.sh` gets them with
//! upstream's code. A test without its files, or without `MONGODB_URI`, is
//! skipped.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/UnifiedSpecTest.php

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::runner::{TestCase, TestRunner};
use crate::util::{Checked, Stop, uri};

/// The tests that upstream does not run, by the start of their names, and
/// the reasons.
const INCOMPLETE_GROUPS: [(&str, &str); 52] = [
    (
        "causal-consistency/causal consistency write commands include afterClusterTime",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "causal-consistency/causal consistency bulkWrite include afterClusterTime",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "client-side-encryption/namedKMS",
        "UTF schema 1.18 is not supported (PHPLIB-1328)",
    ),
    (
        "load-balancers/cursors are correctly pinned to connections for load-balanced clusters",
        "PHPC does not implement CMAP",
    ),
    (
        "load-balancers/transactions are correctly pinned to connections for load-balanced clusters",
        "PHPC does not implement CMAP",
    ),
    (
        "load-balancers/state change errors are correctly handled",
        "PHPC does not implement CMAP",
    ),
    (
        "load-balancers/wait queue timeout errors include details about checked out connections",
        "PHPC does not implement CMAP",
    ),
    (
        "retryable-reads/retryable reads handshake failures",
        "Handshakes are not retried (CDRIVER-4532)",
    ),
    (
        "retryable-writes/retryable writes handshake failures",
        "Handshakes are not retried (CDRIVER-4532)",
    ),
    (
        "crud/bypassDocumentValidation",
        "bypassDocumentValidation is handled by libmongoc (PHPLIB-1576)",
    ),
    (
        "retryable-reads/gridfs-download:",
        "Upstream specifications not yet updated for $eq-wrapped file IDs (PHPLIB-1929)",
    ),
    (
        "retryable-reads/gridfs-download-serverErrors:",
        "Upstream specifications not yet updated for $eq-wrapped file IDs (PHPLIB-1929)",
    ),
    (
        "collection-management/listCollections-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/aggregate-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/BulkWrite deleteMany-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/BulkWrite deleteOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/BulkWrite replaceOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/BulkWrite updateMany-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/BulkWrite updateOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/client bulkWrite delete-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/client bulkWrite replaceOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/client bulkWrite update-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/count-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/countDocuments-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/db-aggregate-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/deleteMany-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/deleteOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/distinct-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/estimatedDocumentCount-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/find-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/findOneAndDelete-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/findOneAndReplace-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/findOneAndUpdate-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/insertMany-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/insertOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/replaceOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/updateMany-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/updateOne-rawData",
        "rawData option will not be implemented",
    ),
    (
        "index-management/index management-rawData",
        "rawData option will not be implemented",
    ),
    (
        "crud/aggregate-querySettings",
        "querySettings option is not implemented yet (PHPLIB-2007)",
    ),
    (
        "crud/countDocuments-querySettings",
        "querySettings option is not implemented yet (PHPLIB-2007)",
    ),
    (
        "crud/distinct-querySettings",
        "querySettings option is not implemented yet (PHPLIB-2007)",
    ),
    (
        "crud/find-querySettings",
        "querySettings option is not implemented yet (PHPLIB-2007)",
    ),
    (
        "sessions/snapshot-sessions: Find operation with snapshot and snapshot time",
        "getSnapshotTime not implemented yet (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "sessions/snapshot-sessions: Distinct operation with snapshot and snapshot time",
        "getSnapshotTime not implemented yet (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "sessions/snapshot-sessions: Aggregate operation with snapshot and snapshot time",
        "getSnapshotTime not implemented yet (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "sessions/snapshot-sessions: countDocuments operation with snapshot and snapshot time",
        "getSnapshotTime not implemented yet (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "sessions/snapshot-sessions: Mixed operation with snapshot and snapshotTime",
        "getSnapshotTime not implemented yet (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "sessions/snapshot-sessions: Aggregate operation with snapshot",
        "Cluster time is not sent in first command sent out on single-threaded connections (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "sessions/snapshot-sessions: Mixed operation with snapshot",
        "Cluster time is not sent in first command sent out on single-threaded connections (PHPLIB-1725, PHPC-2658)",
    ),
    (
        "transactions/backpressure-",
        "Backpressure tests rely on libmongoc (PHPLIB-1719)",
    ),
    (
        "change-streams/change-streams-nsType: nsType is present when creating timeseries",
        "Failing on MongoDB 9.0 (PHPLIB-1836)",
    ),
];

/// The tests that upstream does not run, by their names.
const INCOMPLETE_TESTS: [(&str, &str); 16] = [
    (
        "load-balancers/monitoring events include correct fields: poolClearedEvent events include serviceId",
        "PHPC does not implement CMAP",
    ),
    (
        "transactions/commit: reset session state commit",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "transactions/commit: reset session state abort",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "transactions/retryable-writes: increment txnNumber",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "transactions-convenient-api/callback-aborts: withTransaction still succeeds if callback aborts and runs extra op",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "transactions-convenient-api/callback-commits: withTransaction still succeeds if callback commits and runs extra op",
        "afterClusterTime is not sent on writes pending libmongoc support (PHPLIB-1834, DRIVERS-3274)",
    ),
    (
        "transactions/mongos-recovery-token: commitTransaction retry fails on new mongos",
        "isMaster failpoints cannot be disabled",
    ),
    (
        "transactions/pin-mongos: remain pinned after non-transient error on commit",
        "Blocked on DRIVERS-2104",
    ),
    (
        "transactions/pin-mongos: unpin after transient error within a transaction and commit",
        "isMaster failpoints cannot be disabled",
    ),
    (
        "valid-pass/assertNumberConnectionsCheckedOut: basic assertion succeeds",
        "PHPC does not implement CMAP",
    ),
    (
        "valid-pass/entity-client-cmap-events: events are captured during an operation",
        "PHPC does not implement CMAP",
    ),
    (
        "valid-pass/expectedEventsForClient-eventType: eventType can be set to command and cmap",
        "PHPC does not implement CMAP",
    ),
    (
        "valid-pass/expectedEventsForClient-eventType: eventType defaults to command if unset",
        "PHPC does not implement CMAP",
    ),
    (
        "valid-pass/expectedEventsForClient-topologyDescriptionChangedEvent: can assert on values of newDescription and previousDescription fields",
        "SDAM events are not observed by the unified test runner",
    ),
    (
        "index-management/search index operations ignore read and write concern: listSearchIndexes ignores read and write concern",
        "libmongoc appends readConcern to aggregate command",
    ),
    (
        "run-command/runCursorCommand: does not close the cursor when receiving an empty batch",
        "Uses an invalid object name",
    ),
];

/// The tests change the whole server: one runs at a time.
pub fn server_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let lock = LOCK.lock();
    #[expect(
        clippy::disallowed_methods,
        reason = "a failed test leaves nothing in the lock"
    )]
    lock.unwrap_or_else(PoisonError::into_inner)
}

/// A test that this port cannot pass; see docs/differences.md.
const SOCKET_TIMEOUT_TEST: (&str, &str) = (
    "transactions/error-labels-blockConnection: add RetryableWriteError and UnknownTransactionCommitResult labels to connection errors",
    "the Rust driver does not support socketTimeoutMS",
);

/// Tests that PHP's extension fails too with a URI without `replicaSet`,
/// which the tests upstream always have.
const SINGLE_SERVER_TESTS: [(&str, &str); 2] = [
    (
        "run-command/runCommand: always attaches $db and implicit lsid to given command and omits default readPreference",
        "libmongoc sends the read preference primaryPreferred to a single server",
    ),
    (
        "run-command/runCommand: does not attach primary $readPreference to given command",
        "libmongoc sends the read preference primaryPreferred to a single server",
    ),
];

/// `setUp()`: the reason to not run the test `name`.
fn incomplete(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    INCOMPLETE_TESTS
        .iter()
        .chain([&SOCKET_TIMEOUT_TEST])
        .find(|(test, _)| *test == name)
        .or_else(|| {
            INCOMPLETE_GROUPS
                .iter()
                .find(|(group, _)| lower.starts_with(&group.to_lowercase()))
        })
        .or_else(|| {
            let single = !uri().is_some_and(|uri| uri.contains("replicaSet"));
            SINGLE_SERVER_TESTS
                .iter()
                .find(|(test, _)| single && *test == name)
        })
        .map(|(_, reason)| *reason)
}

/// `provideTests($directory, $testGroup)`: the JSON files, in the order of
/// their names.
fn files(directory: &str) -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../upstream/mongodb/mongodb/tests/specifications/source")
        .join(directory);
    let Ok(entries) = root.read_dir() else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    files
}

/// Runs the tests of a directory. `judge` tells what the result of a test
/// means.
fn run_directory(directory: &str, group: &str, judge: fn(Checked) -> Checked) {
    let _lock = server_lock();
    let files = files(directory);
    let Some(uri) = uri().filter(|_| !files.is_empty()) else {
        eprintln!("{group}: skipped, no MONGODB_URI or no test files");
        return;
    };
    let runner = TestRunner::new(&uri).unwrap();
    let (mut passed, mut failures) = (0, Vec::new());
    let mut skipped: BTreeMap<String, usize> = BTreeMap::new();
    for path in &files {
        for test in TestCase::from_file(path).unwrap() {
            let name = format!("{group}/{}", test.name);
            if let Some(reason) = incomplete(&name) {
                *skipped.entry(reason.to_owned()).or_default() += 1;
                continue;
            }
            match judge(runner.run(&test)) {
                Ok(()) => passed += 1,
                Err(Stop::Skipped(reason) | Stop::Incomplete(reason)) => {
                    *skipped.entry(reason).or_default() += 1;
                }
                Err(stop) => failures.push(format!("{name}: {stop:?}")),
            }
        }
    }
    eprintln!(
        "{group}: {passed} passed, {} skipped, {} failed. Skipped: {skipped:#?}",
        skipped.values().sum::<usize>(),
        failures.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn testCausalConsistency() {
    run_directory("causal-consistency/tests", "causal-consistency", |result| {
        result
    });
}

#[test]
fn testChangeStreams() {
    run_directory("change-streams/tests/unified", "change-streams", |result| {
        result
    });
}

#[test]
fn testCollectionManagement() {
    run_directory(
        "collection-management/tests",
        "collection-management",
        |result| result,
    );
}

#[test]
fn testCommandMonitoring() {
    run_directory(
        "command-logging-and-monitoring/tests/monitoring",
        "command-monitoring",
        |result| result,
    );
}

#[test]
fn testCrud() {
    run_directory("crud/tests/unified", "crud", |result| result);
}

#[test]
fn testGridFS() {
    run_directory("gridfs/tests", "gridfs", |result| result);
}

#[test]
fn testLoadBalancers() {
    run_directory("load-balancers/tests", "load-balancers", |result| result);
}

#[test]
fn testReadWriteConcern() {
    run_directory(
        "read-write-concern/tests/operation",
        "read-write-concern",
        |result| result,
    );
}

#[test]
fn testWriteConcernErrors() {
    run_directory(
        "read-write-concern/tests/write-concern-errors",
        "write-concern-errors",
        |result| result,
    );
}

#[test]
fn testRetryableReads() {
    run_directory(
        "retryable-reads/tests/unified",
        "retryable-reads",
        |result| result,
    );
}

#[test]
fn testRetryableWrites() {
    run_directory(
        "retryable-writes/tests/unified",
        "retryable-writes",
        |result| result,
    );
}

#[test]
fn testRunCommand() {
    run_directory("run-command/tests/unified", "run-command", |result| result);
}

#[test]
fn testSessions() {
    run_directory("sessions/tests", "sessions", |result| result);
}

#[test]
fn testTransactions() {
    run_directory("transactions/tests/unified", "transactions", |result| {
        result
    });
}

#[test]
fn testTransactionsConvenientApi() {
    run_directory(
        "transactions-convenient-api/tests/unified",
        "transactions-convenient-api",
        |result| result,
    );
}

#[test]
fn testVersionedApi() {
    run_directory("versioned-api/tests", "versioned-api", |result| result);
}

#[test]
fn testPassingTests() {
    run_directory(
        "unified-test-format/tests/valid-pass",
        "valid-pass",
        |result| result,
    );
}

/// The tests must fail. A schema version that is not supported is a
/// failure here, a skipped test is not.
#[test]
fn testFailingTests() {
    run_directory(
        "unified-test-format/tests/valid-fail",
        "valid-fail",
        |result| match result {
            Ok(()) => Err(Stop::Failure(
                "Expected test to throw an exception".to_owned(),
            )),
            Err(Stop::Skipped(reason)) => Err(Stop::Skipped(reason)),
            Err(_) => Ok(()),
        },
    );
}

/// The files need a server with search indexes: MongoDB Atlas.
#[test]
fn testIndexManagement() {
    run_directory("index-management/tests", "index-management", |_| {
        Err(Stop::Skipped(
            "Search indexes are only supported on Atlas".to_owned(),
        ))
    });
}
