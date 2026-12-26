//! A subscriber that shows each command of a client.
//!
//! After `examples/command_logger.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Document;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::monitoring::{
    CommandFailedEvent, CommandStartedEvent, CommandSubscriber, CommandSucceededEvent,
};

fn json(document: &Value) -> Result<String, Thrown> {
    Ok(Document::from_php(document)?.to_relaxed_extended_json())
}

struct CommandLogger {
    print: fn(&str),
}

impl CommandSubscriber for CommandLogger {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        (self.print)(&format!("{} command started", event.command_name()));
        (self.print)(&format!("command: {}\n", json(&event.command()?)?));
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        (self.print)(&format!("{} command succeeded", event.command_name()));
        (self.print)(&format!("reply: {}\n", json(&event.reply()?)?));
        Ok(())
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        let error = event.error();
        (self.print)(&format!("{} command failed", event.command_name()));
        (self.print)(&format!("reply: {}", json(&event.reply()?)?));
        (self.print)(&format!("exception: {}", error.class));
        (self.print)(&format!("exception.code: {}", error.code));
        (self.print)(&format!("exception.message: {}\n", error.message));
        Ok(())
    }
}

/// Runs the example. `print` gets each line of the output.
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    client.add_subscriber(Arc::new(CommandLogger { print }))?;

    let collection = client.get_collection("test", "command_logger", &none)?;
    collection.drop(&none)?;
    let documents = PhpArray::list((1..=3).map(|x| Value::Array(php_array!["x" => x])));
    collection.insert_many(&documents, &none)?;
    collection.update_many(
        &php_array!["x" => php_array!["$gt" => 1]].into(),
        &php_array!["$set" => php_array!["y" => 1]].into(),
        &none,
    )?;

    let cursor = collection.find(&none.into(), &php_array!["batchSize" => 2])?;
    for document in cursor.documents() {
        print(&json(&document?)?);
    }
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), Thrown> {
    run(|line| println!("{line}"))
}
