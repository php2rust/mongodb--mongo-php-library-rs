//! Upstream: mongodb/mongodb tests/ClientFunctionalTest.php

#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::Command;
use php2rs_ext_mongodb::driver::monitoring::{CommandStartedEvent, CommandSubscriber, Subscriber};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::builder::{Pipeline, query, stage};

use crate::support::*;

/// `setUp()`: a client, and a fixture in a database of its own, which does
/// not exist.
fn set_up(test: &str) -> Option<(Client, Functional)> {
    let database = own_database(test);
    let fixture = functional_in(&database, &format!("ClientFunctionalTest::{test}"))?;
    let client = Client::new(uri().as_deref(), &PhpArray::new(), &PhpArray::new()).unwrap();
    client.drop_database(&database, &PhpArray::new()).unwrap();
    Some((client, fixture))
}

#[test]
fn testGetManager() {
    let Some((client, fixture)) = set_up("testGetManager") else {
        return;
    };
    // The manager runs commands on the server of the client.
    let cursor = client
        .manager()
        .execute_command(
            &fixture.database,
            &Command::new(&j("{'ping': 1}"), &PhpArray::new()).unwrap(),
            &PhpArray::new(),
        )
        .unwrap();
    assert_eq!(1, cursor.to_array().unwrap().len());
}

#[test]
fn testDropDatabase() {
    let Some((client, fixture)) = set_up("testDropDatabase") else {
        return;
    };
    fixture.insert(&[j("{'x': 1}")]);
    client
        .drop_database(&fixture.database, &PhpArray::new())
        .unwrap();
    fixture.assert_collection_count(0);
}

#[test]
fn testListDatabases() {
    let Some((client, fixture)) = set_up("testListDatabases") else {
        return;
    };
    fixture.insert(&[j("{'x': 1}")]);
    let databases = client.list_databases(&PhpArray::new()).unwrap();
    let database = databases
        .iter()
        .find(|database| database.name() == fixture.database)
        .expect("the database exists");
    assert!(!database.is_empty());
    assert!(database.size_on_disk() > 0);
    fixture.drop_database();
}

#[test]
fn testListDatabaseNames() {
    let Some((client, fixture)) = set_up("testListDatabaseNames") else {
        return;
    };
    fixture.insert(&[j("{'x': 1}")]);
    let names = client.list_database_names(&PhpArray::new()).unwrap();
    assert!(names.contains(&Value::from(fixture.database.as_str())));
    fixture.drop_database();
}

#[test]
fn testStartSession() {
    if let Some((client, _)) = set_up("testStartSession") {
        client.start_session(&PhpArray::new()).unwrap();
    }
}

/// Counts the started commands.
#[derive(Default)]
struct Counter(AtomicUsize);

impl CommandSubscriber for Counter {
    fn command_started(&self, _event: &CommandStartedEvent) -> Result<(), Thrown> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

#[test]
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
fn testAddAndRemoveSubscriber() {
    let Some((client, _)) = set_up("testAddAndRemoveSubscriber") else {
        return;
    };
    let (added, removed) = (Arc::new(Counter::default()), Arc::new(Counter::default()));
    client.add_subscriber(added.clone()).unwrap();
    let subscriber: Subscriber = removed.clone();
    client.add_subscriber(subscriber.clone()).unwrap();
    client.remove_subscriber(&subscriber).unwrap();
    let ping = Command::new(&j("{'ping': 1}"), &PhpArray::new()).unwrap();
    client
        .manager()
        .execute_command("admin", &ping, &PhpArray::new())
        .unwrap();
    assert_eq!(1, added.0.load(Ordering::Relaxed));
    assert_eq!(0, removed.0.load(Ordering::Relaxed));
}

#[test]
fn testWatchWithBuilderPipeline() {
    let Some((client, fixture)) = set_up("testWatchWithBuilderPipeline") else {
        return;
    };
    let insert = php_array!["operationType" => query::eq("insert").unwrap()];
    let pipeline = Pipeline::new(&PhpArray::list([stage::r#match(insert).unwrap()])).unwrap();
    let mut change_stream = client.watch(&pipeline, &PhpArray::new()).unwrap();
    fixture.insert(&[j("{'x': 3}")]);
    // The whole server is watched: other tests insert documents too.
    change_stream.next().unwrap();
    assert!(change_stream.valid());
    let event = change_stream.current().unwrap().unwrap();
    assert_equals(
        &Value::from("insert"),
        &get(&event, "operationType").unwrap(),
    );
    fixture.drop_database();
}
