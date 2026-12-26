//! Writes in a transaction. It needs a replica set or a sharded cluster.
//!
//! After `examples/with_transaction.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::functions::with_transaction;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Document;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::Session;

/// Runs the example. `print` gets each line of the output.
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    let collection = client.get_collection("test", "with_transaction", &none)?;
    collection.drop(&none)?;

    let insert_data = |session: &Session| {
        let options = php_array!["session" => Value::new_object(session.clone())];
        let documents = PhpArray::list((1..=3).map(|x| Value::Array(php_array!["x" => x])));
        collection.insert_many(&documents, &options)?;
        collection.update_many(
            &php_array!["x" => php_array!["$gt" => 1]].into(),
            &php_array!["$set" => php_array!["y" => 1]].into(),
            &options,
        )?;
        Ok(())
    };
    let session = client.start_session(&none)?;
    with_transaction(&session, insert_data, &none)?;

    let cursor = collection.find(&none.clone().into(), &none)?;
    for document in cursor.documents() {
        print(&Document::from_php(&document?)?.to_relaxed_extended_json());
    }
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), Thrown> {
    run(|line| println!("{line}"))
}
