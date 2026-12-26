//! An aggregation with a `$group` stage.
//!
//! After `examples/aggregate.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;

use php2rs_compatibility_tools::value::random::random_int;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::Client;
use php2rs_mongodb_mongodb::php2rs_ext_mongodb::bson::Document;

/// Runs the example. `print` gets each line of the output.
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    let collection = client.get_collection("test", "aggregate", &none)?;
    collection.drop(&none)?;

    let documents = (0..100)
        .map(|_| {
            Ok(Value::Array(
                php_array!["randomValue" => random_int(0, 1000)?],
            ))
        })
        .collect::<Result<Vec<_>, Thrown>>()?;
    collection.insert_many(&PhpArray::list(documents), &none)?;

    let remainder = php_array!["$mod" => PhpArray::list(["$randomValue".into(), Value::Int(2)])];
    let odd = PhpArray::list([Value::Int(1), Value::Array(remainder.clone())]);
    let group = php_array![
        "_id" => Value::Null,
        "totalCount" => php_array!["$sum" => 1],
        "evenCount" => php_array!["$sum" => remainder],
        "oddCount" => php_array!["$sum" => php_array!["$subtract" => odd]],
        "maxValue" => php_array!["$max" => "$randomValue"],
        "minValue" => php_array!["$min" => "$randomValue"],
    ];
    let pipeline = PhpArray::list([Value::Array(php_array!["$group" => group])]);
    let cursor = collection.aggregate(&pipeline, &none)?;
    for document in cursor.documents() {
        print(&Document::from_php(&document?)?.to_relaxed_extended_json());
    }
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), Thrown> {
    run(|line| println!("{line}"))
}
