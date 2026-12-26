//! Upstream: mongodb/mongodb tests/PsrLogAdapterTest.php tests/LogNonGenuineHostTest.php

#[expect(clippy::disallowed_types, reason = "the type of a shared logger")]
use std::sync::Arc;
use std::sync::Mutex;

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_ext_mongodb::driver::monitoring::{log_level, mongoc_log};
use php2rs_mongodb_mongodb::functions::{add_logger, remove_logger};
use php2rs_mongodb_mongodb::{Client, PsrLogAdapter};
use psr_log::{Context, LogLevel, LoggerInterface, SharedLogger, context};

use crate::support::*;

type Record = (LogLevel, String, Context);

/// `createTestPsrLogger()`.
#[derive(Default)]
struct TestLogger(Mutex<Vec<Record>>);

impl LoggerInterface for TestLogger {
    fn log(&self, level: LogLevel, message: &str, context: Context) {
        self.0
            .lock()
            .unwrap()
            .push((level, message.to_owned(), context));
    }
}

/// The records of a logger while `body` runs.
#[expect(clippy::disallowed_types, reason = "the type of a shared logger")]
fn logged(body: impl FnOnce()) -> Vec<Record> {
    let logger = Arc::new(TestLogger::default());
    let shared: SharedLogger = logger.clone();
    add_logger(shared.clone());
    body();
    remove_logger(&shared);
    std::mem::take(&mut *logger.0.lock().unwrap())
}

fn record(level: LogLevel, message: &str, domain: &str) -> Record {
    (level, message.to_owned(), context([("domain", domain)]))
}

#[test]
fn testAddAndRemoveLoggerFunctions() {
    let write = |number: i64| {
        let (first, second) = (number, number + 1);
        mongoc_log(
            log_level::INFO,
            &format!("domain{first}"),
            &format!("info{first}"),
        )
        .unwrap();
        PsrLogAdapter::write_log(
            PsrLogAdapter::INFO,
            &format!("domain{second}"),
            &format!("info{second}"),
        )
        .unwrap();
    };
    // Another logger stays, as the one of upstream's `setUp()`.
    let all = logged(|| {
        write(1);
        let logs = logged(|| write(3));
        write(5);
        assert_eq!(
            vec![
                record(LogLevel::Info, "info3", "domain3"),
                record(LogLevel::Info, "info4", "domain4"),
            ],
            logs
        );
    });
    assert_eq!(6, all.len());
}

#[test]
fn testLog() {
    let logs = logged(|| {
        for (level, domain, message) in [
            (log_level::ERROR, "domain1", "error"),
            (log_level::CRITICAL, "domain2", "critical"),
            (log_level::WARNING, "domain3", "warning"),
            (log_level::MESSAGE, "domain4", "message"),
            (log_level::INFO, "domain5", "info"),
            (log_level::DEBUG, "domain6", "debug"),
        ] {
            mongoc_log(level, domain, message).unwrap();
        }
    });
    assert_eq!(
        vec![
            record(LogLevel::Error, "error", "domain1"),
            record(LogLevel::Error, "critical", "domain2"),
            record(LogLevel::Warning, "warning", "domain3"),
            record(LogLevel::Notice, "message", "domain4"),
            record(LogLevel::Info, "info", "domain5"),
            record(LogLevel::Debug, "debug", "domain6"),
        ],
        logs
    );
}

#[test]
fn testWriteLogWithInvalidLevel() {
    for level in [-1, 9] {
        expect_exception_message(
            PsrLogAdapter::write_log(level, "domain", "message"),
            "MongoDB\\Exception\\UnexpectedValueException",
            &format!(
                "Expected level to be >= 0 and <= 8, {level} given for domain \"domain\" and message: message"
            ),
        );
    }
}

#[test]
fn testWriteLog() {
    let levels = [
        (PsrLogAdapter::EMERGENCY, LogLevel::Emergency, "emergency"),
        (PsrLogAdapter::ALERT, LogLevel::Alert, "alert"),
        (PsrLogAdapter::CRITICAL, LogLevel::Critical, "critical"),
        (PsrLogAdapter::ERROR, LogLevel::Error, "error"),
        (PsrLogAdapter::WARN, LogLevel::Warning, "warn"),
        (PsrLogAdapter::NOTICE, LogLevel::Notice, "notice"),
        (PsrLogAdapter::INFO, LogLevel::Info, "info"),
        (PsrLogAdapter::DEBUG, LogLevel::Debug, "debug"),
        (PsrLogAdapter::TRACE, LogLevel::Debug, "trace"),
    ];
    let logs = logged(|| {
        for (level, _, message) in levels {
            PsrLogAdapter::write_log(level, "domain", message).unwrap();
        }
    });
    let expected: Vec<Record> = levels
        .iter()
        .map(|(_, level, message)| record(*level, message, "domain"))
        .collect();
    assert_eq!(expected, logs);
}

/// The logs of `new Client($uri)`. The SRV records do not exist.
fn client_logs(uri: &str) -> Vec<Record> {
    logged(|| {
        let result = Client::new(Some(uri), &PhpArray::new(), &PhpArray::new());
        assert!(result.is_ok() || uri.starts_with("mongodb+srv://"));
    })
}

fn supportability_message(name: &str, page: &str) -> Record {
    record(
        LogLevel::Info,
        &format!(
            "You appear to be connected to a {name} cluster. For more information regarding feature compatibility and support please visit https://www.mongodb.com/supportability/{page}"
        ),
        "mongoc",
    )
}

/// `provideCosmosUris()`.
#[test]
fn testCosmosUriLogsInfoMessage() {
    for uri in [
        "mongodb://a.mongo.cosmos.azure.com:19555/",
        "mongodb://a.MONGO.COSMOS.AZURE.COM:19555/",
        "mongodb+srv://a.mongo.cosmos.azure.com/",
        "mongodb+srv://A.MONGO.COSMOS.AZURE.COM/",
        "mongodb://a.example.com:27017,b.mongo.cosmos.azure.com:19555/",
    ] {
        let expected = [supportability_message("CosmosDB", "cosmosdb")];
        assert_eq!(expected, client_logs(uri).as_slice(), "{uri}");
    }
}

/// `provideDocumentDbUris()`.
#[test]
fn testDocumentDbUriLogsInfoMessage() {
    for uri in [
        "mongodb://a.docdb.amazonaws.com:27017/",
        "mongodb://a.docdb-elastic.amazonaws.com:27017/",
        "mongodb://a.DOCDB.AMAZONAWS.COM:27017/",
        "mongodb://a.DOCDB-ELASTIC.AMAZONAWS.COM:27017/",
        "mongodb+srv://a.DOCDB.AMAZONAWS.COM/",
        "mongodb+srv://a.DOCDB-ELASTIC.AMAZONAWS.COM/",
        "mongodb://a.example.com:27017,b.docdb.amazonaws.com:27017/",
        "mongodb://a.example.com:27017,b.docdb-elastic.amazonaws.com:27017/",
    ] {
        let expected = [supportability_message("DocumentDB", "documentdb")];
        assert_eq!(expected, client_logs(uri).as_slice(), "{uri}");
    }
}

/// `provideGenuineUris()`.
#[test]
fn testGenuineUriDoesNotLog() {
    for uri in [
        "mongodb://a.example.com:27017,b.example.com:27017/",
        "mongodb://a.mongodb.net:27017",
        "mongodb+srv://a.example.com/",
        "mongodb+srv://a.mongodb.net/",
        "mongodb://a.mongo.cosmos.azure.com.tld:19555/",
        "mongodb://a.docdb.amazonaws.com.tld:27017/",
        "mongodb://a.docdb-elastic.amazonaws.com.tld:27017/",
        "mongodb+srv://a.mongo.cosmos.azure.com.tld/",
        "mongodb+srv://a.docdb.amazonaws.com.tld/",
        "mongodb+srv://a.docdb-elastic.amazonaws.com.tld/",
    ] {
        assert!(client_logs(uri).is_empty(), "{uri}");
    }
}
