//! Upstream: mongodb/mongodb tests/Database/DatabaseFunctionalTest.php tests/Database/BuilderDatabaseFunctionalTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::{ReadPreference, WriteConcern};
use php2rs_mongodb_mongodb::Database;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};
use php2rs_mongodb_mongodb::gridfs::Bucket;

use crate::support::*;

fn set_up(test: &str) -> Option<Functional> {
    functional(&format!("DatabaseFunctionalTest::{test}"))
}

/// `new Database($this->manager, $name, $options)` with a manager that
/// connects to no server.
fn unconnected(name: &str, options: &PhpArray) -> Result<Database, Thrown> {
    Database::new(unconnected_manager(), name, options)
}

#[track_caller]
fn assert_debug_entry(expected: &Value, debug: &PhpArray, name: &str) {
    assert!(
        same(expected, debug.get(&Key::from(name)).unwrap()),
        "{name}"
    );
}

#[test]
fn testConstructorDatabaseNameArgument() {
    for name in ["", "foo.bar", "foo\0bar"] {
        expect_exception(unconnected(name, &PhpArray::new()), INVALID_ARGUMENT);
    }
}

/// `provideInvalidConstructorOptions()`.
#[test]
fn testConstructorOptionTypeChecks() {
    for options in option_data_provider(vec![
        ("builderEncoder", invalid_object_values(false)),
        ("readConcern", invalid_read_concern_values(false)),
        ("readPreference", invalid_read_preference_values(false)),
        ("typeMap", invalid_array_values(false)),
        ("writeConcern", invalid_write_concern_values(false)),
    ]) {
        expect_exception(unconnected("db", &options), INVALID_ARGUMENT);
    }
}

#[test]
fn testGetManager() {
    let manager = unconnected_manager();
    let database = Database::new(manager.clone(), "db", &PhpArray::new()).unwrap();
    assert!(database.manager().is_same(&manager));
}

/// `__toString()` is `getDatabaseName()`.
#[test]
fn testToString() {
    let database = unconnected("db", &PhpArray::new()).unwrap();
    assert_eq!("db", database.database_name());
}

fn primary() -> PhpArray {
    let primary = ReadPreference::new(ReadPreference::PRIMARY).unwrap();
    php_array!["readPreference" => primary.object()]
}

/// The reply of `ping`.
fn ping(test: &str, options: &PhpArray) -> Option<Value> {
    let database = set_up(test)?.database();
    let cursor = database.command(&j("{'ping': 1}"), options).unwrap();
    Some(cursor.to_array().unwrap().remove(0))
}

#[test]
fn testCommand() {
    if let Some(reply) = ping("testCommand", &primary()) {
        assert!(matches!(reply, Value::Object(_)));
        assert_equals(&Value::Int(1), &get(&reply, "ok").unwrap());
    }
}

#[test]
fn testCommandDoesNotInheritReadPreference() {
    let Some(fixture) = set_up("testCommandDoesNotInheritReadPreference") else {
        return;
    };
    let secondary = ReadPreference::new(ReadPreference::SECONDARY).unwrap();
    let options = php_array!["readPreference" => secondary.object()];
    let database = fixture.database().with_options(&options).unwrap();
    let cursor = database
        .command(&j("{'ping': 1}"), &PhpArray::new())
        .unwrap();
    assert!(cursor.server().unwrap().is_primary());
}

#[test]
fn testCommandAppliesTypeMapToCursor() {
    let options = with(&primary(), "typeMap", j("{'root': 'array'}"));
    if let Some(reply) = ping("testCommandAppliesTypeMapToCursor", &options) {
        assert!(matches!(reply, Value::Array(_)));
        assert_equals(&Value::Int(1), &get(&reply, "ok").unwrap());
    }
}

#[test]
fn testCommandCommandArgumentTypeCheck() {
    let database = unconnected("db", &PhpArray::new()).unwrap();
    document_argument_checks(|command| database.command(command, &PhpArray::new()).map(drop));
}

#[test]
fn testDrop() {
    let test = "DatabaseFunctionalTest::testDrop";
    let Some(fixture) = functional_in(&own_database("DatabaseDrop"), test) else {
        return;
    };
    fixture.insert(&[j("{'x': 1}")]);
    fixture.database().drop(&PhpArray::new()).unwrap();
    fixture.assert_collection_count(0);
}

#[test]
fn testDropCollection() {
    let Some(fixture) = set_up("testDropCollection") else {
        return;
    };
    fixture.insert(&[j("{'x': 1}")]);
    fixture
        .database()
        .drop_collection(&fixture.collection, &PhpArray::new())
        .unwrap();
    fixture.assert_collection_exists(&fixture.collection, false);
}

/// `$database->{$collectionName}` is `getCollection($collectionName)`.
#[test]
fn testGetSelectsCollectionAndInheritsOptions() {
    let majority = WriteConcern::new(&Value::from(WriteConcern::MAJORITY), None, None).unwrap();
    let options = php_array!["writeConcern" => majority.object()];
    let database = unconnected("db", &options).unwrap();
    let debug = database
        .get_collection("c", &PhpArray::new())
        .unwrap()
        .debug_info();
    assert_same_manager(database.manager(), &debug);
    assert_debug_entry(&Value::from("db"), &debug, "databaseName");
    assert_debug_entry(&Value::from("c"), &debug, "collectionName");
    assert_same_options(&options, &debug);
}

#[test]
fn testModifyCollection() {
    let Some(fixture) = set_up("testModifyCollection") else {
        return;
    };
    let database = fixture.database();
    database
        .create_collection(&fixture.collection, &PhpArray::new())
        .unwrap();
    fixture.create_indexes(vec![ja(
        "{'key': {'lastAccess': 1}, 'expireAfterSeconds': 3}",
    )]);
    let reply = database
        .modify_collection(
            &fixture.collection,
            &ja("{'index': {'keyPattern': {'lastAccess': 1}, 'expireAfterSeconds': 1000}}"),
            &ja("{'typeMap': {'root': 'array', 'document': 'array'}}"),
        )
        .unwrap();
    assert_equals(&Value::Int(1), &at(&reply, "ok"));
    assert!(same(&Value::Int(3), &at(&reply, "expireAfterSeconds_old")));
    assert!(same(
        &Value::Int(1000),
        &at(&reply, "expireAfterSeconds_new")
    ));
}

/// Renames the collection of `test`, with one document, to the database
/// `to_database`.
fn rename(test: &str, to_database: Option<&str>, options: &PhpArray) {
    let Some(fixture) = set_up(test) else {
        return;
    };
    let name = format!("{}.renamed", fixture.collection);
    let target = Functional {
        manager: fixture.manager.clone(),
        database: to_database.unwrap_or(&fixture.database).to_owned(),
        collection: name.clone(),
    };
    target.drop_collection(&name);
    fixture.insert(&[j("{'_id': 1}")]);
    fixture
        .database()
        .rename_collection(&fixture.collection, &name, to_database, options)
        .unwrap();
    fixture.assert_collection_exists(&fixture.collection, false);
    target.assert_collection_exists(&name, true);
    assert_same_documents(&[j("{'_id': 1}")], &target.find());
    if to_database.is_some() {
        target.drop_database();
    } else {
        target.drop_collection(&name);
    }
}

#[test]
fn testRenameCollectionToSameDatabase() {
    rename(
        "testRenameCollectionToSameDatabase",
        None,
        &php_array!["dropTarget" => true],
    );
}

#[test]
fn testRenameCollectionToDifferentDatabase() {
    let database = format!("{}_database_renamed", database_name());
    rename(
        "testRenameCollectionToDifferentDatabase",
        Some(&database),
        &PhpArray::new(),
    );
}

#[test]
fn testSelectCollectionInheritsOptions() {
    let options = stub_options();
    let database = unconnected("db", &options).unwrap();
    let debug = database
        .select_collection("c", &PhpArray::new())
        .unwrap()
        .debug_info();
    assert_same_manager(database.manager(), &debug);
    assert_debug_entry(&Value::from("db"), &debug, "databaseName");
    assert_debug_entry(&Value::from("c"), &debug, "collectionName");
    assert_same_options(&options, &debug);
}

#[test]
fn testSelectCollectionPassesOptions() {
    let options = stub_options();
    let debug = unconnected("db", &PhpArray::new())
        .unwrap()
        .select_collection("c", &options)
        .unwrap()
        .debug_info();
    assert_same_options(&options, &debug);
}

#[test]
fn testWithOptionsInheritsOptions() {
    let options = stub_options();
    let database = unconnected("db", &options).unwrap();
    let debug = database
        .with_options(&PhpArray::new())
        .unwrap()
        .debug_info();
    assert_same_manager(database.manager(), &debug);
    assert_debug_entry(&Value::from("db"), &debug, "databaseName");
    assert_same_options(&options, &debug);

    let encrypted = php_array!["autoEncryptionEnabled" => true];
    let database = unconnected("db", &encrypted).unwrap();
    assert_auto_encryption_enabled(&database.with_options(&PhpArray::new()).unwrap());
}

#[test]
fn testWithOptionsPassesOptions() {
    let database = unconnected("db", &PhpArray::new()).unwrap();
    let options = stub_options();
    let debug = database.with_options(&options).unwrap().debug_info();
    assert_same_options(&options, &debug);
    let encrypted = php_array!["autoEncryptionEnabled" => true];
    assert_auto_encryption_enabled(&database.with_options(&encrypted).unwrap());
}

/// Both values of `$pipelineAsArray`: the stages in an array, and in a
/// `Pipeline`.
#[test]
fn testBuilderAggregate() {
    let Some(fixture) = functional("BuilderDatabaseFunctionalTest::testAggregate") else {
        return;
    };
    let database = fixture.database();
    let documents = ["{'x': 1}", "{'x': 2}", "{'x': 3}"].map(jo);
    let stages = PhpArray::list([
        stage::documents(PhpArray::list(documents)).unwrap(),
        stage::bucket_auto(
            expression::int_field_path("x").unwrap(),
            2,
            Optional::Undefined,
            Optional::Undefined,
        )
        .unwrap(),
    ]);
    let pipeline = Pipeline::new(&stages).unwrap();
    for cursor in [
        database.aggregate(&stages, &PhpArray::new()),
        database.aggregate(&pipeline, &PhpArray::new()),
    ] {
        assert_eq!(2, cursor.unwrap().to_array().unwrap().len());
    }
}

/// Both values of `$pipelineAsArray`.
#[test]
fn testBuilderWatch() {
    let test = "BuilderDatabaseFunctionalTest::testWatch";
    let Some(fixture) = functional_in(&own_database("BuilderWatch"), test) else {
        return;
    };
    let database = fixture.database();
    let insert = php_array!["operationType" => query::eq("insert").unwrap()];
    let stages = PhpArray::list([stage::r#match(insert).unwrap()]);
    let pipeline = Pipeline::new(&stages).unwrap();
    for change_stream in [
        database.watch(&stages, &PhpArray::new()),
        database.watch(&pipeline, &PhpArray::new()),
    ] {
        let mut change_stream = change_stream.unwrap();
        fixture.insert(&[j("{'x': 3}")]);
        change_stream.next().unwrap();
        assert!(change_stream.valid());
        let event = change_stream.current().unwrap().unwrap();
        assert_equals(&Value::from("insert"), &at(&event, "operationType"));
    }
    fixture.drop_database();
}

/// The options of the bucket tests: `stubOptions()` without the builder
/// encoder, which a bucket does not have.
fn bucket_options() -> PhpArray {
    let mut options = stub_options();
    options.remove(&Key::from("builderEncoder"));
    options
}

#[test]
fn testGetGridFSBucketInheritsOptions() {
    let options = bucket_options();
    let database = unconnected("db", &options).unwrap();
    let debug = database
        .get_grid_fs_bucket(&PhpArray::new())
        .unwrap()
        .debug_info();
    assert_debug_entry(&Value::from("db"), &debug, "databaseName");
    assert_debug_entry(&Value::from("fs"), &debug, "bucketName");
    assert_debug_entry(&Value::Int(261_120), &debug, "chunkSizeBytes");
    assert_same_options(&options, &debug);
}

#[track_caller]
fn bucket_passes_options(bucket: fn(&Database, &PhpArray) -> Result<Bucket, Thrown>) {
    let mut options = bucket_options();
    options.insert("bucketName", Value::from("custom_fs"));
    options.insert("chunkSizeBytes", Value::Int(8192));
    let database = unconnected("db", &PhpArray::new()).unwrap();
    let debug = bucket(&database, &options).unwrap().debug_info();
    assert_debug_entry(&Value::from("db"), &debug, "databaseName");
    assert_same_options(&options, &debug);
}

#[test]
fn testGetGridFSBucketPassesOptions() {
    bucket_passes_options(Database::get_grid_fs_bucket);
}

#[test]
fn testSelectGridFSBucketPassesOptions() {
    bucket_passes_options(Database::select_grid_fs_bucket);
}
