//! The prose tests of the specifications about retries: client
//! backpressure, retryable writes and the convenient API for transactions.
//!
//! Upstream: mongodb/mongodb tests/SpecTests/ClientBackpressure/Prose1_OpRetryExponentialBackoffTest.php tests/SpecTests/ClientBackpressure/Prose3_OverloadErrorMaxRetryTest.php tests/SpecTests/ClientBackpressure/Prose4_OverloadErrorMaxAdaptiveRetriesTest.php tests/SpecTests/RetryableWrites/Prose3_ReturnOriginalErrorTest.php tests/SpecTests/TransactionsConvenientApi/Prose1_CallbackRaisesCustomErrorTest.php tests/SpecTests/TransactionsConvenientApi/Prose4_RetryBackoffIsEnforcedTest.php

#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
use std::sync::Arc;
use std::time::{Duration, Instant};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::monitoring::{CommandSubscriber, CommandSucceededEvent};
use php2rs_ext_mongodb::driver::{Command, Manager, WriteResult, has_error_label};
use php2rs_ext_mongodb::exception::RUNTIME_EXCEPTION;
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::functions::with_transaction;
use php2rs_mongodb_mongodb::operation::WithTransaction;

use crate::support::*;

const OVERLOADED: &str = "'errorLabels': ['SystemOverloadedError', 'RetryableError']";

/// The collection of a client with `uri_options`.
fn collection(fixture: &Functional, uri_options: &str) -> Collection {
    fixture
        .client(&ja(uri_options))
        .get_collection(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap()
}

/// The jitter of the driver's own waits cannot be set, as upstream: only
/// the longest possible time is checked.
#[test]
fn testOperationRetryUsesExponentialBackoff() {
    let Some(fixture) = functional("Prose1_OpRetryExponentialBackoffTest") else {
        return;
    };
    let client = fixture.client(&PhpArray::new());
    let collection = client
        .select_collection(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap();
    let mut operation = WithTransaction::new(
        |session| {
            let options = php_array!["session" => Value::new_object(session.clone())];
            collection.insert_one(&j("{'a': 1}"), &options).map(drop)
        },
        &PhpArray::new(),
    );
    let session = client.start_session(&PhpArray::new()).unwrap();
    let _guard = fail_point_lock();
    fixture.fail_command(
        &Value::from("alwaysOn"),
        &ja(&format!(
            "{{'failCommands': ['insert'], 'errorCode': 2, {OVERLOADED}}}"
        )),
    );
    let start = Instant::now();
    let result = operation.execute(&session);
    let elapsed = start.elapsed();
    fixture.disable_fail_point();
    expect_exception(result, "MongoDB\\Driver\\Exception\\ServerException");
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}

/// The number of `find` commands when the server is always overloaded.
#[track_caller]
fn finds_when_overloaded(test: &str, uri_options: &str) -> Option<usize> {
    let fixture = functional(test)?;
    let collection = collection(&fixture, uri_options);
    let _guard = fail_point_lock();
    // 462 is IngressRequestRateLimitExceeded.
    fixture.fail_command(
        &Value::from("alwaysOn"),
        &ja(&format!(
            "{{'failCommands': ['find'], 'errorCode': 462, {OVERLOADED}}}"
        )),
    );
    let mut result = None;
    let commands = observe(|| result = Some(collection.find(&j("{}"), &PhpArray::new())));
    fixture.disable_fail_point();
    let thrown = expect_exception(result.unwrap(), RUNTIME_EXCEPTION);
    assert!(has_error_label(&thrown, "RetryableError"));
    assert!(has_error_label(&thrown, "SystemOverloadedError"));
    let is_find = |command: &&ObservedCommand| command.started.command_name() == "find";
    Some(commands.iter().filter(is_find).count())
}

#[test]
fn testOverloadErrorsAreRetriedMaxRetryTimes() {
    let finds = finds_when_overloaded("Prose3_OverloadErrorMaxRetryTest", "{}");
    assert!(finds.is_none_or(|finds| finds == 3), "{finds:?}");
}

#[test]
fn testOverloadErrorsAreRetriedMaxAdaptiveRetryTimes() {
    let finds = finds_when_overloaded(
        "Prose4_OverloadErrorMaxAdaptiveRetriesTest",
        "{'maxAdaptiveRetries': 1}",
    );
    assert!(finds.is_none_or(|finds| finds == 2), "{finds:?}");
}

/// Step 3: after the first insert, the next one fails with code 10107.
struct SecondFailPoint {
    manager: Manager,
    command: Value,
}

impl CommandSubscriber for SecondFailPoint {
    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        if event.command_name() == "insert" {
            let command = Command::new(&self.command, &PhpArray::new())?;
            self.manager
                .execute_command("admin", &command, &PhpArray::new())?;
        }
        Ok(())
    }
}

#[test]
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
fn testNoWritesPerformedErrorReturnsOriginalError() {
    let Some(fixture) = functional("Prose3_ReturnOriginalErrorTest") else {
        return;
    };
    let client = fixture.client(&ja("{'retryWrites': true}"));
    let _guard = fail_point_lock();
    // Step 2.
    fixture.fail_command(
        &j("{'times': 1}"),
        &ja("{
            'failCommands': ['insert'], 'errorLabels': ['RetryableWriteError'],
            'writeConcernError': {'code': 91}
        }"),
    );
    client
        .add_subscriber(Arc::new(SecondFailPoint {
            manager: fixture.manager.clone(),
            // Only for this client: the other tests insert at the same time.
            command: jv(
                "{
                    'configureFailPoint': 'failCommand', 'mode': {'times': 1},
                    'data': {
                        'failCommands': ['insert'], 'errorCode': 10107, 'appName': '?0',
                        'errorLabels': ['RetryableWriteError', 'NoWritesPerformed']
                    }
                }",
                &[app_name(&fixture.collection).into()],
            ),
        }))
        .unwrap();
    // Step 4.
    let result = client
        .select_collection(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap()
        .insert_one(&j("{'write': 1}"), &PhpArray::new());
    fixture.disable_fail_point();
    let thrown = expect_exception(result, "MongoDB\\Driver\\Exception\\BulkWriteException");
    let Some(Value::Object(result)) = thrown.property("writeResult") else {
        panic!("no write result");
    };
    let result = result.downcast_ref::<WriteResult>().unwrap();
    assert_eq!(91, result.write_concern_error().unwrap().code);
}

#[test]
fn testCallbackRaisesCustomError() {
    let Some(fixture) = functional("Prose1_CallbackRaisesCustomErrorTest") else {
        return;
    };
    let session = fixture
        .client(&PhpArray::new())
        .start_session(&PhpArray::new())
        .unwrap();
    let mut attempts = 0;
    let callback = |_: &_| {
        attempts += 1;
        Err(Thrown::new(RUNTIME_EXCEPTION, "Custom error", 0))
    };
    let result = with_transaction(&session, callback, &PhpArray::new());
    let thrown = expect_exception(result, RUNTIME_EXCEPTION);
    assert_eq!("Custom error", thrown.message.to_string_lossy());
    assert_eq!(1, attempts);
}

#[test]
fn testBackoffIsEnforced() {
    let Some(fixture) = functional("Prose4_RetryBackoffIsEnforcedTest") else {
        return;
    };
    let client = fixture.client(&PhpArray::new());
    let collection = client
        .select_collection(&fixture.database, &fixture.collection, &PhpArray::new())
        .unwrap();
    collection.insert_one(&j("{}"), &PhpArray::new()).unwrap();
    let session = client.start_session(&PhpArray::new()).unwrap();
    let mut operation = WithTransaction::new(
        |session| {
            let options = php_array!["session" => Value::new_object(session.clone())];
            collection.insert_one(&j("{}"), &options).map(drop)
        },
        &PhpArray::new(),
    );
    let _guard = fail_point_lock();
    let mut time = |jitter: f64| {
        operation.set_jitter_generator(move || jitter);
        fixture.fail_command(
            &j("{'times': 13}"),
            &ja("{'failCommands': ['commitTransaction'], 'errorCode': 251}"),
        );
        let start = Instant::now();
        operation.execute(&session).unwrap();
        start.elapsed().as_secs_f64()
    };
    let without_backoff = time(0.0);
    let with_backoff = time(1.0);
    let difference = with_backoff - without_backoff;
    assert!((difference - 2.3).abs() < 0.5, "{difference}");
}
