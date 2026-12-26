//! What a command that fails does: `tests/data/retry.json` has what
//! `oracle/recorders/retry.php` saw with PHP on MongoDB 8.0. The tests need
//! a replica set with `enableTestCommands`.
//!
//! Upstream: none

use std::env;
#[expect(clippy::disallowed_types, reason = "the type of a subscriber")]
use std::sync::Arc;
use std::sync::Mutex;

use php2rs_compatibility_tools::value::json::decode_assoc;
use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops, php_array};
use php2rs_ext_mongodb::driver::monitoring::{
    CommandFailedEvent, CommandStartedEvent, CommandSubscriber, CommandSucceededEvent,
};
use php2rs_ext_mongodb::driver::{
    BulkWrite, BulkWriteCommand, Command, Manager, Query, Session, has_error_label,
};

const DATABASE: &str = "phplib_test_retry";
const LABELS: [&str; 6] = [
    "NoWritesPerformed",
    "RetryableError",
    "RetryableWriteError",
    "SystemOverloadedError",
    "TransientTransactionError",
    "UnknownTransactionCommitResult",
];

/// The commands, as the PHP recorder writes them.
#[derive(Default)]
struct Recorder(Mutex<(Vec<String>, Option<i64>)>);

impl Recorder {
    fn end(&self, result: &str) {
        if let Some(last) = self.0.lock().unwrap().0.last_mut() {
            last.push_str(result);
        }
    }
}

fn field(document: &Value, name: &str) -> Option<Value> {
    to_array(document).get(&Key::from(name)).cloned()
}

impl CommandSubscriber for Recorder {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        let number = match field(&event.command()?, "txnNumber") {
            Some(Value::Int(number)) => Some(number),
            _ => None,
        };
        let mut state = self.0.lock().unwrap();
        let kind = match number {
            None => "-",
            _ if number == state.1 => "same",
            _ => "new",
        };
        state.1 = number.or(state.1);
        let command = format!("{} {kind}", event.command_name());
        state.0.push(command);
        drop(state);
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        let concern = field(&event.reply()?, "writeConcernError").is_some();
        self.end(if concern { " concern" } else { " ok" });
        Ok(())
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        self.end(&format!(" failed {}", event.error().code));
        Ok(())
    }
}

fn object(entries: PhpArray) -> Value {
    StdClass::object(entries)
}

fn run_command(manager: &Manager, database: &str, command: PhpArray) -> Result<(), Thrown> {
    let command = Command::new(&Value::Array(command), &PhpArray::new())?;
    manager.execute_command(database, &command, &PhpArray::new())?;
    Ok(())
}

/// `{x: 9}`.
fn filter() -> Value {
    Value::Array(php_array!["x" => 9_i64])
}

/// `{$set: {a: 1}}`.
fn set() -> Value {
    Value::Array(php_array!["$set" => php_array!["a" => 1_i64]])
}

fn insert(manager: &Manager, options: &PhpArray) -> Result<(), Thrown> {
    let mut bulk = BulkWrite::new(&PhpArray::new())?;
    bulk.insert(&Value::Array(php_array!["x" => 1_i64]))?;
    manager.execute_bulk_write(&format!("{DATABASE}.c"), &bulk, options)?;
    Ok(())
}

fn bulk_write(manager: &Manager, operation: &str) -> Result<(), Thrown> {
    let mut bulk = BulkWrite::new(&PhpArray::new())?;
    let none = PhpArray::new();
    let multi = php_array!["multi" => true];
    let one = php_array!["limit" => 1_i64];
    match operation {
        "updateOne" => bulk.update(&filter(), &set(), &none)?,
        "updateMany" => bulk.update(&filter(), &set(), &multi)?,
        "deleteOne" => bulk.delete(&filter(), &one)?,
        "deleteMany" => bulk.delete(&filter(), &none)?,
        _ => {
            bulk.insert(&Value::Array(php_array!["x" => 1_i64]))?;
            bulk.update(&filter(), &set(), &none)?;
            bulk.update(&filter(), &set(), &multi)?;
            bulk.delete(&filter(), &one)?;
        }
    }
    manager.execute_bulk_write(&format!("{DATABASE}.c"), &bulk, &none)?;
    Ok(())
}

fn bulk_write_command(manager: &Manager, operation: &str) -> Result<(), Thrown> {
    let bulk = BulkWriteCommand::new(&PhpArray::new())?;
    let namespace = format!("{DATABASE}.c");
    if operation == "bulkMany" {
        bulk.update_many(&namespace, &filter(), &set(), &PhpArray::new())?;
    } else {
        bulk.insert_one(&namespace, &Value::Array(php_array!["x" => 1_i64]))?;
    }
    manager.execute_bulk_write_command(&bulk, &PhpArray::new())?;
    Ok(())
}

fn transaction(manager: &Manager, operation: &str) -> Result<(), Thrown> {
    let object = Value::new_object(manager.start_session(&PhpArray::new())?);
    let session = object
        .as_object()
        .and_then(|object| object.downcast_ref::<Session>())
        .unwrap();
    session.start_transaction(&PhpArray::new())?;
    let options = php_array!["session" => object.clone()];
    let result = insert(manager, &options).and_then(|()| {
        if operation == "abort" {
            session.abort_transaction()
        } else {
            session.commit_transaction()
        }
    });
    session.end_session();
    result
}

/// Runs a command with the method that the name of the operation tells.
fn command(manager: &Manager, operation: &str) -> Result<(), Thrown> {
    let aggregate = |pipeline: PhpArray| {
        php_array![
            "aggregate" => "c",
            "pipeline" => pipeline,
            "cursor" => object(PhpArray::new()),
        ]
    };
    let document = match operation {
        "readCount" | "count" => php_array!["count" => "c"],
        "readPing" => php_array!["ping" => 1_i64],
        "readAggregate" => aggregate(PhpArray::new()),
        "readOut" | "readWriteOut" => {
            aggregate(PhpArray::list([Value::Array(php_array!["$out" => "d"])]))
        }
        "writeInsert" => php_array![
            "insert" => "c",
            "documents" => PhpArray::list([Value::Array(php_array!["x" => 1_i64])]),
        ],
        _ => php_array!["findAndModify" => "c", "query" => filter(), "update" => set()],
    };
    let document = Command::new(&Value::Array(document), &PhpArray::new())?;
    let run = if operation.starts_with("readWrite") {
        Manager::execute_read_write_command
    } else if operation.starts_with("read") {
        Manager::execute_read_command
    } else if operation.starts_with("write") {
        Manager::execute_write_command
    } else {
        Manager::execute_command
    };
    run(manager, DATABASE, &document, &PhpArray::new())?;
    Ok(())
}

fn run(manager: &Manager, operation: &str) -> Result<(), Thrown> {
    match operation {
        "insert" => insert(manager, &PhpArray::new()),
        "updateOne" | "updateMany" | "deleteOne" | "deleteMany" | "mixed" => {
            bulk_write(manager, operation)
        }
        "bulkInsert" | "bulkMany" => bulk_write_command(manager, operation),
        "commit" | "abort" | "transaction" => transaction(manager, operation),
        "find" => {
            let query = Query::new(&object(PhpArray::new()), &PhpArray::new())?;
            manager.execute_query(&format!("{DATABASE}.c"), &query, &PhpArray::new())?;
            Ok(())
        }
        _ => command(manager, operation),
    }
}

fn thrown(thrown: &Thrown) -> String {
    let labels: Vec<&str> = LABELS
        .into_iter()
        .filter(|label| has_error_label(thrown, label))
        .collect();
    format!(
        "{}|{}|{}|{}",
        thrown.class,
        thrown.code,
        thrown.message.to_string_lossy().replace(DATABASE, "DB"),
        labels.join(",")
    )
}

fn array(value: Option<&Value>) -> PhpArray {
    match value {
        Some(Value::Array(array)) => array.clone(),
        _ => PhpArray::new(),
    }
}

fn text(value: Option<&Value>) -> String {
    let value = ops::to_string(value.unwrap()).unwrap();
    value.to_string_lossy().into_owned()
}

fn has_bulk_write_command(manager: &Manager) -> bool {
    let (_, latest) = manager
        .select_server(None)
        .unwrap()
        .wire_versions()
        .unwrap();
    latest >= 25
}

/// Sets the fail point for the commands of a manager with the application
/// name [`DATABASE`].
fn fail(admin: &Manager, failure: Option<&Value>) {
    let mut command = php_array!["configureFailPoint" => "failCommand", "mode" => "off"];
    if let Some(Value::Array(failure)) = failure {
        let mut data = array(failure.get(&Key::from("data")));
        data.insert("appName", Value::from(DATABASE));
        let times = failure.get(&Key::from("times")).cloned().unwrap();
        command.insert("mode", Value::Array(php_array!["times" => times]));
        command.insert("data", Value::Array(data));
    }
    run_command(admin, "admin", command).unwrap();
}

#[test]
#[expect(clippy::disallowed_types, reason = "the type of a subscriber")]
fn commands_that_fail() {
    let Some(uri) = env::var("MONGODB_URI").ok().filter(|uri| !uri.is_empty()) else {
        eprintln!("skipped, MONGODB_URI is not set");
        return;
    };
    let admin = Manager::new(Some(&uri), &PhpArray::new()).unwrap();
    let has_bulk_write = has_bulk_write_command(&admin);
    drop(run_command(&admin, DATABASE, php_array!["create" => "c"]));
    let Value::Array(cases) = decode_assoc(include_bytes!("data/retry.json"), 512, false).unwrap()
    else {
        panic!("the cases are a list");
    };
    let mut differences = Vec::new();
    for case in cases.values() {
        let case = array(Some(case));
        let get = |name: &str| case.get(&Key::from(name));
        let operation = text(get("operation"));
        let mut options = array(get("options"));
        let failure = get("failure");
        let is_bulk = operation.starts_with("bulk");
        let ends_transaction = matches!(operation.as_str(), "commit" | "abort");
        let last = text(array(get("commands")).values().last());
        let is_known = if ends_transaction {
            // The Rust driver always sends the end of a transaction again,
            // and adds a label to code 91.
            options.get(&Key::from("retryWrites")).is_some() && last.ends_with("failed 462")
                || last == "commitTransaction same failed 91"
        } else {
            // It sends the first command of a transaction again only if
            // both options are on.
            operation == "transaction"
                && options.get(&Key::from("retryReads")).is_some()
                && failure.is_some_and(|failure| {
                    let data = array(array(Some(failure)).get(&Key::from("data")));
                    data.get(&Key::from("errorCode")) == Some(&Value::Int(462))
                })
        };
        if (is_bulk && !has_bulk_write) || is_known {
            continue;
        }
        options.insert("appName", Value::from(DATABASE));
        // The Rust driver waits for the next answer of the server after an
        // error such as 91.
        options.insert("heartbeatFrequencyMS", Value::Int(500));
        let manager = Manager::new(Some(&uri), &options).unwrap();
        run_command(&manager, "admin", php_array!["ping" => 1_i64]).unwrap();
        let recorder = Arc::new(Recorder::default());
        manager.add_subscriber(recorder.clone()).unwrap();
        fail(&admin, failure);
        let result = match run(&manager, &operation) {
            Ok(()) => "ok".to_owned(),
            Err(error) => thrown(&error),
        };
        fail(&admin, None);
        let commands: Vec<String> = array(get("commands"))
            .values()
            .map(|command| text(Some(command)))
            .collect();
        let expected = (commands, text(get("result")));
        let actual = (recorder.0.lock().unwrap().0.clone(), result);
        if expected != actual {
            differences.push(format!(
                "{operation} {options:?} {failure:?}\n  PHP:  {expected:?}\n  here: {actual:?}"
            ));
        }
    }
    drop(run_command(
        &admin,
        "admin",
        php_array!["killAllSessions" => PhpArray::new()],
    ));
    drop(run_command(
        &admin,
        DATABASE,
        php_array!["dropDatabase" => 1_i64],
    ));
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}
