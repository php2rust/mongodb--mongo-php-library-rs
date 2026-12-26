//! Upstream: mongodb/mongodb tests/Collection/CollectionFunctionalTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::{ReadConcern, Session, WriteConcern};
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::codec::EncoderObject;
use php2rs_mongodb_mongodb::operation::Count;

use crate::fixtures::test_document_codec;
use crate::support::*;

fn set_up(test: &str) -> Option<Functional> {
    functional(&format!("CollectionFunctionalTest::{test}"))
}

/// `new Collection($this->manager, $databaseName, $collectionName,
/// $options)` with a manager that connects to no server.
fn unconnected(database: &str, name: &str, options: &PhpArray) -> Result<Collection, Thrown> {
    Collection::new(unconnected_manager(), database, name, options)
}

#[test]
fn testConstructorDatabaseNameArgument() {
    for name in ["", "foo.bar", "foo\0bar"] {
        expect_exception(unconnected(name, "c", &PhpArray::new()), INVALID_ARGUMENT);
    }
}

#[test]
fn testConstructorCollectionNameArgument() {
    for name in ["", "foo\0bar"] {
        expect_exception(unconnected("db", name, &PhpArray::new()), INVALID_ARGUMENT);
    }
}

#[test]
fn testConstructorAllowsDotInCollectionName() {
    let collection = unconnected("db", "foo.bar", &PhpArray::new()).unwrap();
    assert_eq!("foo.bar", collection.collection_name());
}

/// `provideInvalidConstructorOptions()`.
#[test]
fn testConstructorOptionTypeChecks() {
    for options in option_data_provider(vec![
        ("builderEncoder", invalid_object_values(false)),
        ("codec", invalid_document_codec_values()),
        ("readConcern", invalid_read_concern_values(false)),
        ("readPreference", invalid_read_preference_values(false)),
        ("typeMap", invalid_array_values(false)),
        ("writeConcern", invalid_write_concern_values(false)),
    ]) {
        expect_exception(unconnected("db", "c", &options), INVALID_ARGUMENT);
    }
}

#[test]
fn testGetBuilderEncoder() {
    let encoder = EncoderObject::new("Encoder", NoEncoder).object();
    let options = php_array!["builderEncoder" => encoder.clone()];
    let collection = unconnected("db", "c", &options).unwrap();
    assert!(same(&encoder, collection.builder_encoder()));
}

#[test]
fn testGetCodec() {
    let codec = test_document_codec();
    let collection = unconnected("db", "c", &php_array!["codec" => codec.clone()]).unwrap();
    assert!(collection.codec().is_some());
    let debug = collection.debug_info();
    assert!(same(&codec, debug.get(&Key::from("codec")).unwrap()));
}

#[test]
fn testGetManager() {
    let manager = unconnected_manager();
    let collection = Collection::new(manager.clone(), "db", "c", &PhpArray::new()).unwrap();
    assert!(collection.manager().is_same(&manager));
}

/// `__toString()` is `getNamespace()`.
#[test]
fn testToString() {
    testGetNamespace();
}

#[test]
fn testGetNamespace() {
    let collection = unconnected("db", "c", &PhpArray::new()).unwrap();
    assert_eq!("db.c", collection.namespace());
    assert_eq!("db", collection.database_name());
    assert_eq!("c", collection.collection_name());
}

#[test]
fn testAggregateWithinTransaction() {
    let pipeline = ja("[{'$match': {'_id': {'$lt': 3}}}]");
    read_in_transaction(
        "CollectionFunctionalTest::testAggregateWithinTransaction",
        |fixture, options| fixture.collection().aggregate(&pipeline, options),
    );
}

#[test]
fn testFindWithinTransaction() {
    read_in_transaction(
        "CollectionFunctionalTest::testFindWithinTransaction",
        |fixture, options| {
            fixture
                .collection()
                .find(&j("{'_id': {'$lt': 3}}"), options)
        },
    );
}

#[test]
fn testCreateIndexSplitsCommandOptions() {
    let Some(fixture) = set_up("testCreateIndexSplitsCommandOptions") else {
        return;
    };
    let write_concern = WriteConcern::new(&Value::Int(1), None, None).unwrap();
    let options = php_array![
        "comment" => "foo",
        "commitQuorum" => "majority",
        "maxTimeMS" => 10000_i64,
        "session" => fixture.session(),
        "sparse" => true,
        "unique" => true,
        "writeConcern" => write_concern.object(),
    ];
    let commands = observe(|| {
        fixture
            .collection()
            .create_index(&j("{'x': 1}"), &options)
            .unwrap();
    });
    for path in [
        "comment",
        "commitQuorum",
        "lsid",
        "maxTimeMS",
        "writeConcern",
        "indexes.0.sparse",
        "indexes.0.unique",
    ] {
        assert!(commands[0].at(path).is_some(), "{path}");
    }
}

/// `provideTypeMapOptionsAndExpectedDocuments()`.
#[test]
fn testDistinctWithTypeMap() {
    let Some(fixture) = set_up("testDistinctWithTypeMap") else {
        return;
    };
    fixture.insert(&[
        jo("{'x': {'foo': 'bar'}}"),
        jo("{'x': 4}"),
        jo("{'x': {'foo': {'foo': 'bar'}}}"),
    ]);
    let nested = |inner: Value| php_array!["foo" => inner];
    let bar = || php_array!["foo" => "bar"];
    let array = Value::Array;
    for (type_map, first, second) in [
        (
            "{'root': 'array', 'document': 'array'}",
            array(bar()),
            array(nested(array(bar()))),
        ),
        (
            "{'root': 'object', 'document': 'array'}",
            object(bar()),
            object(nested(array(bar()))),
        ),
        (
            "{'root': 'array', 'document': 'stdClass'}",
            array(bar()),
            array(nested(object(bar()))),
        ),
    ] {
        let values = fixture
            .collection()
            .with_options(&php_array!["typeMap" => j(type_map)])
            .unwrap()
            .distinct("x", &j("[]"), &PhpArray::new())
            .unwrap();
        let mut values: Vec<Value> = values.values().cloned().collect();
        values.sort_by_key(|value| (!matches!(value, Value::Int(_)), json_encode(value)));
        assert_equals(
            &array(PhpArray::list([Value::Int(4), first, second])),
            &array(PhpArray::list(values)),
        );
    }
}

#[test]
fn testDrop() {
    let Some(fixture) = set_up("testDrop") else {
        return;
    };
    let collection = fixture.collection();
    let result = collection
        .insert_one(&j("{'x': 1}"), &PhpArray::new())
        .unwrap();
    assert_eq!(1, result.inserted_count().unwrap());
    collection.drop(&PhpArray::new()).unwrap();
    fixture.assert_collection_exists(&fixture.collection, false);
}

#[test]
fn testDropIndexShouldNotAllowWildcardCharacter() {
    let collection = unconnected("db", "c", &PhpArray::new()).unwrap();
    expect_exception(
        collection.drop_index("*", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
}

#[test]
fn testExplain() {
    let Some(fixture) = set_up("testExplain") else {
        return;
    };
    fixture.create_fixtures(3);
    let filter = j("{'x': {'$gte': 1}}");
    let count = Count::new(
        &fixture.database,
        &fixture.collection,
        &filter,
        &PhpArray::new(),
    )
    .unwrap();
    let result = fixture
        .collection()
        .explain(&count, &PhpArray::new())
        .unwrap();
    assert!(get(&result, "queryPlanner").is_some());
}

#[test]
fn testFindOne() {
    let Some(fixture) = set_up("testFindOne") else {
        return;
    };
    fixture.create_fixtures(5);
    let document = fixture
        .collection()
        .find_one(
            &j("{'_id': {'$lt': 5}}"),
            &ja("{'skip': 1, 'sort': {'x': -1}}"),
        )
        .unwrap();
    assert_same_document(&j("{'_id': 3, 'x': 33}"), &document);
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
    let collection = fixture.collection();
    let result = collection
        .insert_one(&j("{'_id': 1}"), &PhpArray::new())
        .unwrap();
    assert_eq!(1, result.inserted_count().unwrap());
    collection.rename(&name, to_database, options).unwrap();
    fixture.assert_collection_exists(&fixture.collection, false);
    target.assert_collection_exists(&name, true);
    let document = target
        .collection()
        .find_one(&j("[]"), &PhpArray::new())
        .unwrap();
    assert_same_document(&j("{'_id': 1}"), &document);
    if to_database.is_some() {
        target.drop_database();
    } else {
        target.drop_collection(&name);
    }
}

#[test]
fn testRenameToSameDatabase() {
    rename(
        "testRenameToSameDatabase",
        None,
        &php_array!["dropTarget" => true],
    );
}

#[test]
fn testRenameToDifferentDatabase() {
    let database = format!("{}_collection_renamed", database_name());
    rename(
        "testRenameToDifferentDatabase",
        Some(&database),
        &PhpArray::new(),
    );
}

#[test]
fn testWithOptionsInheritsOptions() {
    let manager = unconnected_manager();
    let options = with(&stub_options(), "codec", test_document_codec());
    let collection = Collection::new(manager.clone(), "db", "c", &options).unwrap();
    let debug = collection
        .with_options(&PhpArray::new())
        .unwrap()
        .debug_info();
    assert_same_manager(&manager, &debug);
    assert_eq!(
        Some(&Value::from("db")),
        debug.get(&Key::from("databaseName"))
    );
    assert_eq!(
        Some(&Value::from("c")),
        debug.get(&Key::from("collectionName"))
    );
    assert_same_options(&options, &debug);

    let encrypted = php_array!["autoEncryptionEnabled" => true];
    let collection = Collection::new(manager, "db", "c", &encrypted).unwrap();
    assert_auto_encryption_enabled(&collection.with_options(&PhpArray::new()).unwrap());
}

#[test]
fn testWithOptionsPassesOptions() {
    let collection = unconnected("db", "c", &PhpArray::new()).unwrap();
    let options = with(&stub_options(), "codec", test_document_codec());
    let debug = collection.with_options(&options).unwrap().debug_info();
    assert_same_options(&options, &debug);
    let encrypted = php_array!["autoEncryptionEnabled" => true];
    assert_auto_encryption_enabled(&collection.with_options(&encrypted).unwrap());
}

type Method = fn(&Collection, &PhpArray) -> Result<(), Thrown>;

/// `collectionMethodClosures()`: the methods that a transaction allows,
/// and whether they read or write.
const METHODS: [(&str, &str, Method); 16] = [
    ("aggregate", "r", |collection, options| {
        let pipeline = ja("[{'$match': {'_id': {'$lt': 3}}}]");
        collection.aggregate(&pipeline, options).map(drop)
    }),
    ("bulkWrite insertOne", "w", |collection, options| {
        let operations = ja("[{'insertOne': [{'test': 'foo'}]}]");
        collection.bulk_write(&operations, options).map(drop)
    }),
    ("countDocuments", "r", |collection, options| {
        collection.count_documents(&j("[]"), options).map(drop)
    }),
    ("deleteMany", "w", |collection, options| {
        collection.delete_many(&foo(), options).map(drop)
    }),
    ("deleteOne", "w", |collection, options| {
        collection.delete_one(&foo(), options).map(drop)
    }),
    ("distinct", "r", |collection, options| {
        collection.distinct("_id", &j("[]"), options).map(drop)
    }),
    ("find", "r", |collection, options| {
        collection.find(&foo(), options).map(drop)
    }),
    ("findOne", "r", |collection, options| {
        collection.find_one(&foo(), options).map(drop)
    }),
    ("findOneAndDelete", "w", |collection, options| {
        collection.find_one_and_delete(&foo(), options).map(drop)
    }),
    ("findOneAndReplace", "w", |collection, options| {
        collection
            .find_one_and_replace(&foo(), &j("[]"), options)
            .map(drop)
    }),
    ("findOneAndUpdate", "w", |collection, options| {
        collection
            .find_one_and_update(&foo(), &set_updated(), options)
            .map(drop)
    }),
    ("insertMany", "w", |collection, options| {
        let documents = ja("[{'test': 'foo'}, {'test': 'bar'}]");
        collection.insert_many(&documents, options).map(drop)
    }),
    ("insertOne", "w", |collection, options| {
        collection.insert_one(&foo(), options).map(drop)
    }),
    ("replaceOne", "w", |collection, options| {
        collection.replace_one(&foo(), &j("[]"), options).map(drop)
    }),
    ("updateMany", "w", |collection, options| {
        collection
            .update_many(&foo(), &set_updated(), options)
            .map(drop)
    }),
    ("updateOne", "w", |collection, options| {
        collection
            .update_one(&foo(), &set_updated(), options)
            .map(drop)
    }),
];

fn foo() -> Value {
    j("{'test': 'foo'}")
}

fn set_updated() -> Value {
    j("{'$set': {'updated': 1}}")
}

/// Calls `body` for each method of the kind `kind` ("" for all), with a
/// session that has a transaction.
fn in_transaction(test: &str, kind: &str, body: impl Fn(&str, &Functional, Method, &Value)) {
    let Some(fixture) = set_up(test) else {
        return;
    };
    fixture.create_collection(&PhpArray::new());
    for (name, _, method) in METHODS
        .into_iter()
        .filter(|(_, read_write, _)| read_write.contains(kind))
    {
        let session_object = fixture.session();
        let session: &Session = session_object.as_object().unwrap().downcast_ref().unwrap();
        session.start_transaction(&PhpArray::new()).unwrap();
        body(name, &fixture, method, &session_object);
        session.end_session();
    }
}

fn concerns() -> PhpArray {
    php_array![
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "writeConcern" => WriteConcern::new(&Value::Int(1), None, None).unwrap().object(),
    ]
}

#[test]
fn testMethodDoesNotInheritReadWriteConcernInTransaction() {
    let test = "testMethodDoesNotInheritReadWriteConcernInTransaction";
    in_transaction(test, "", |name, fixture, method, session| {
        let collection = fixture.collection().with_options(&concerns()).unwrap();
        let commands = observe(|| {
            method(&collection, &php_array!["session" => session.clone()]).unwrap();
        });
        assert!(!commands.is_empty(), "{name}");
        for command in commands {
            assert!(command.at("writeConcern").is_none(), "{name}");
            assert!(command.at("readConcern").is_none(), "{name}");
        }
    });
}

/// Each method of the kind `kind` refuses the option `option` in a
/// transaction.
fn refuses_concern(test: &str, kind: &str, option: &str, concern: &str) {
    in_transaction(test, kind, |_, fixture, method, session| {
        let value = concerns().get(&Key::from(option)).cloned().unwrap();
        let options = with(&php_array!["session" => session.clone()], option, value);
        expect_exception_message(
            method(&fixture.collection(), &options),
            "MongoDB\\Exception\\UnsupportedException",
            &format!("Cannot set {concern} after starting a transaction"),
        );
    });
}

#[test]
fn testMethodInTransactionWithWriteConcernOption() {
    let test = "testMethodInTransactionWithWriteConcernOption";
    refuses_concern(test, "w", "writeConcern", "write concern");
}

#[test]
fn testMethodInTransactionWithReadConcernOption() {
    let test = "testMethodInTransactionWithReadConcernOption";
    refuses_concern(test, "r", "readConcern", "read concern");
}
