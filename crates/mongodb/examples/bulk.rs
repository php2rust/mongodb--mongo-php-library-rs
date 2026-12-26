//! Several kinds of writes in one bulk write.
//!
//! After `examples/bulk.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Document;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::driver::WriteConcern;

/// One operation of `bulkWrite()`.
fn write<const N: usize>(name: &str, arguments: [PhpArray; N]) -> Value {
    let arguments = PhpArray::list(arguments.map(Value::Array));
    Value::Array(php_array![name => arguments])
}

/// Runs the example. `print` gets each line of the output.
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    let collection = client.get_collection("test", "bulk", &none)?;
    collection.drop(&none)?;

    let documents = PhpArray::list((0..10).map(|x| Value::Array(php_array!["x" => x])));
    let majority = WriteConcern::new(&"majority".into(), None, None)?;
    collection.insert_many(&documents, &php_array!["writeConcern" => majority.object()])?;

    let greater_than = |x: i64| php_array!["x" => php_array!["$gt" => x]];
    collection.bulk_write(
        &PhpArray::list([
            // A filter.
            write("deleteMany", [greater_than(7)]),
            write("deleteOne", [php_array!["x" => 4]]),
            // A filter and the new document.
            write("replaceOne", [php_array!["x" => 1], php_array!["y" => 1]]),
            // A filter and the update.
            write(
                "updateMany",
                [
                    greater_than(5),
                    php_array!["$set" => php_array!["updateMany" => true]],
                ],
            ),
            write(
                "updateOne",
                [
                    php_array!["x" => 2],
                    php_array!["$set" => php_array!["y" => 2]],
                ],
            ),
            // A document.
            write("insertOne", [php_array!["x" => 10]]),
        ]),
        &none,
    )?;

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
