//! Upstream: mongodb/mongodb tests/SpecTests/PrimaryStepDownSpecTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, ops};
use php2rs_ext_mongodb::driver::Command;
use php2rs_mongodb_mongodb::{BulkWriteResult, Client, Collection};

use crate::support::*;

const INTERRUPTED_AT_SHUTDOWN: i64 = 11_600;
const NOT_PRIMARY: i64 = 10_107;
const SHUTDOWN_IN_PROGRESS: i64 = 91;

struct StepDown {
    fixture: Functional,
    client: Client,
    collection: Collection,
}

/// `setUp()`.
fn set_up(test: &str) -> Option<StepDown> {
    let fixture = functional(&format!("PrimaryStepDownSpecTest::{test}"))?;
    let client = fixture.client(&ja("{
        'retryWrites': false, 'heartbeatFrequencyMS': 500,
        'serverSelectionTimeoutMS': 20000, 'serverSelectionTryOnce': false
    }"));
    let collection = client
        .select_collection(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap();
    collection.drop(&PhpArray::new()).unwrap();
    client
        .select_database(&fixture.database, &PhpArray::new())
        .unwrap()
        .create_collection(&fixture.collection, &PhpArray::new())
        .unwrap();
    Some(StepDown {
        fixture,
        client,
        collection,
    })
}

impl StepDown {
    /// `insertDocuments(1)`.
    fn insert_document(&self) -> Result<BulkWriteResult, Thrown> {
        self.collection.bulk_write(
            &ja("[{'insertOne': [{'test': 1}]}]"),
            &Functional::majority(),
        )
    }

    /// `getTotalConnectionsCreated()`, by this client: the tests that run at
    /// the same time connect to the server too, so the count of the server
    /// (upstream) tells nothing. Each connection has its number.
    fn connection(&self) -> i64 {
        let status = self.client.manager();
        let reply = status
            .execute_command(
                "admin",
                &Command::new(&j("{'hello': 1}"), &PhpArray::new()).unwrap(),
                &PhpArray::new(),
            )
            .unwrap()
            .to_array()
            .unwrap()
            .remove(0);
        ops::to_int(&get(&reply, "connectionId").unwrap())
    }

    /// The insert fails with the code; whether the next command uses the
    /// same connection.
    #[track_caller]
    fn keeps_connection(&self, code: i64) -> bool {
        let _guard = fail_point_lock();
        let before = self.connection();
        let mut data = ja("{'failCommands': ['insert']}");
        data.insert("errorCode", Value::Int(code));
        self.fixture.fail_command(&j("{'times': 1}"), &data);
        let thrown = expect_exception(
            self.insert_document(),
            "MongoDB\\Driver\\Exception\\BulkWriteException",
        );
        assert_eq!(code, thrown.code);
        let after = self.connection();
        let result = self.insert_document().unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
        before == after
    }
}

#[test]
fn testNotPrimaryKeepsConnectionPool() {
    let Some(test) = set_up("testNotPrimaryKeepsConnectionPool") else {
        return;
    };
    assert!(test.keeps_connection(NOT_PRIMARY));
}

#[test]
fn testShutdownResetConnectionPool() {
    let Some(test) = set_up("testShutdownResetConnectionPool") else {
        return;
    };
    assert!(!test.keeps_connection(SHUTDOWN_IN_PROGRESS));
}

#[test]
fn testInterruptedAtShutdownResetConnectionPool() {
    let Some(test) = set_up("testInterruptedAtShutdownResetConnectionPool") else {
        return;
    };
    assert!(!test.keeps_connection(INTERRUPTED_AT_SHUTDOWN));
}
