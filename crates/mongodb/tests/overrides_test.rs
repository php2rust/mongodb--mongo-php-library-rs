//! Child classes of `Client`, `Database` and `Collection`.
//!
//! Upstream: none

use std::sync::Mutex;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::Cursor;
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::model::ResultCursor;
use php2rs_mongodb_mongodb::{
    Client, ClientOverrides, Collection, CollectionOverrides, Database, DatabaseOverrides,
};

/// No server: a method that is not overridden cannot answer.
fn client() -> Client {
    Client::new(
        Some("mongodb://127.0.0.1:1/?serverSelectionTimeoutMS=1"),
        &PhpArray::new(),
        &PhpArray::new(),
    )
    .unwrap()
}

#[derive(Debug, Default)]
struct Drops(Mutex<Vec<PhpArray>>);

#[derive(Debug)]
struct Child(&'static Drops);

impl ClientOverrides for Child {
    fn get_database(&self, name: &str, options: &PhpArray) -> Option<Result<Database, Thrown>> {
        (name == "child").then(|| {
            Ok(client()
                .get_database(name, options)?
                .with_overrides(Self(self.0)))
        })
    }
}

impl DatabaseOverrides for Child {
    fn get_collection(&self, name: &str, options: &PhpArray) -> Option<Result<Collection, Thrown>> {
        Some(
            client()
                .get_collection("child", name, options)
                .map(|collection| collection.with_overrides(Self(self.0))),
        )
    }
}

impl CollectionOverrides for Child {
    fn drop(&self, options: &PhpArray) -> Option<Result<(), Thrown>> {
        self.0.0.lock().unwrap().push(options.clone());
        Some(Ok(()))
    }

    fn find(&self, _: &Value, _: &PhpArray) -> Option<Result<ResultCursor, Thrown>> {
        Some(
            Cursor::from_documents(&[
                Value::from(php_array! {"x" => 1}),
                Value::from(php_array! {"x" => 2}),
            ])
            .map(ResultCursor::Driver),
        )
    }
}

#[test]
fn a_child_class_answers_for_its_methods() {
    let drops: &Drops = Box::leak(Box::default());
    let none = PhpArray::new();
    let client = client().with_overrides(Child(drops));

    let other = client.get_collection("other", "c", &none).unwrap();
    assert!(other.find(&Value::Array(none.clone()), &none).is_err());

    let database = client.select_database("child", &none).unwrap();
    let collection = database.select_collection("c", &none).unwrap();
    assert_eq!("child.c", collection.namespace());
    let options = php_array! {"unknown" => 1};
    collection.drop(&options).unwrap();
    assert_eq!(vec![options.clone()], *drops.0.lock().unwrap());
    let cursor = collection.find(&Value::Array(none.clone()), &none).unwrap();
    cursor.rewind().unwrap();
    assert!(cursor.valid());
    cursor.next().unwrap();
    assert_eq!(Some(1), cursor.key());
    cursor.next().unwrap();
    assert!(!cursor.valid());
    assert!(cursor.is_dead());

    let bucket = Bucket::new(client.manager().clone(), "child", &none)
        .unwrap()
        .with_collections(collection.clone(), collection);
    bucket.files_collection().drop(&options).unwrap();
    assert_eq!(2, drops.0.lock().unwrap().len());
}
