//! A change stream. It needs a replica set or a sharded cluster.
//!
//! After `examples/changestream.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;
use std::time::{Duration, Instant};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Document;

/// Runs the example. `print` gets each line of the output.
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    let collection = client.get_collection("test", "changestream", &none)?;
    collection.drop(&none)?;

    let mut change_stream = collection.watch(&none, &none)?;
    let documents = PhpArray::list((0..10).map(|x| Value::Array(php_array!["x" => x])));
    collection.insert_many(&documents, &none)?;
    change_stream.rewind()?;

    let start = Instant::now();
    while start.elapsed() <= Duration::from_secs(3) {
        if let Some(event) = change_stream.current()? {
            print(&Document::from_php(&event)?.to_relaxed_extended_json());
        }
        change_stream.next()?;
    }
    print("Aborting after 3 seconds...");
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), Thrown> {
    run(|line| println!("{line}"))
}
