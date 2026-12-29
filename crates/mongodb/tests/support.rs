//! The shared helpers of the upstream `TestCase` and
//! `FunctionalTestCase`: invalid values for the option type checks, the
//! database and collection names, and the server the functional tests
//! run against (`MONGODB_URI`; skipped without it).
//!
//! Upstream: mongodb/mongodb tests/TestCase.php tests/FunctionalTestCase.php

use std::fmt::Debug;
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
use std::sync::Arc;
use std::sync::{Mutex, MutexGuard};
use std::{env, slice};

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, json, php_array};
use php2rs_ext_mongodb::bson::{Document, PackedArray};
use php2rs_ext_mongodb::driver::monitoring::{
    CommandFailedEvent, CommandStartedEvent, CommandSubscriber, CommandSucceededEvent, Subscriber,
    add_subscriber, remove_subscriber,
};
use php2rs_ext_mongodb::driver::{
    BulkWrite, Manager, ReadConcern, ReadPreference, Session, WriteConcern,
};
use php2rs_ext_mongodb::exception as driver_exception;
use php2rs_mongodb_mongodb::codec::{Encoder, EncoderObject};
use php2rs_mongodb_mongodb::model::{BsonArray, BsonDocument, IndexInfo, ResultCursor};
use php2rs_mongodb_mongodb::operation::{
    CreateCollection, CreateIndexes, DatabaseCommand, DropCollection, DropDatabase, InsertOne,
    ListCollectionNames, ListIndexes,
};
use php2rs_mongodb_mongodb::{Client, Collection, Database, exception};

use crate::fixtures::{TestObject, test_document_codec};

/// `getDatabaseName()`: `MONGODB_DATABASE`, or `phplib_test`.
pub fn database_name() -> String {
    env::var("MONGODB_DATABASE").unwrap_or_else(|_| "phplib_test".to_owned())
}

/// `getCollectionName()`: one per test, as upstream derives it from the
/// test class and method.
pub fn collection_name(test: &str) -> String {
    test.replace("::", ".")
}

/// `new stdClass()`.
pub fn std_class() -> Value {
    StdClass::object(PhpArray::new())
}

/// `(object) $array`.
pub fn object(array: PhpArray) -> Value {
    StdClass::object(array)
}

/// `PackedArray::fromPHP([])`.
pub fn packed_array() -> Value {
    PackedArray::from_php(&PhpArray::new())
        .expect("an empty list is a BSON array")
        .object()
}

/// `new ReadConcern()`.
pub fn read_concern() -> Value {
    ReadConcern::new(None).object()
}

/// `new ReadPreference(ReadPreference::PRIMARY)`.
pub fn read_preference() -> Value {
    ReadPreference::new(ReadPreference::PRIMARY)
        .expect("primary is a mode")
        .object()
}

/// `new WriteConcern(1)`.
pub fn write_concern() -> Value {
    WriteConcern::new(&Value::Int(1), None, None)
        .expect("w=1 is valid")
        .object()
}

/// `$values` and `null` when `include_null`.
fn with_null(mut values: Vec<Value>, include_null: bool) -> Vec<Value> {
    if include_null {
        values.push(Value::Null);
    }
    values
}

/// `getInvalidArrayValues()`.
pub fn invalid_array_values(include_null: bool) -> Vec<Value> {
    with_null(
        vec![
            Value::Int(123),
            Value::Float(3.14),
            Value::from("foo"),
            Value::Bool(true),
            std_class(),
        ],
        include_null,
    )
}

/// `getInvalidBooleanValues()`.
pub fn invalid_boolean_values(include_null: bool) -> Vec<Value> {
    with_null(
        vec![
            Value::Int(123),
            Value::Float(3.14),
            Value::from("foo"),
            Value::Array(PhpArray::new()),
            std_class(),
        ],
        include_null,
    )
}

/// `getInvalidDocumentValues()`.
pub fn invalid_document_values(include_null: bool) -> Vec<Value> {
    with_null(
        vec![
            Value::Int(123),
            Value::Float(3.14),
            Value::from("foo"),
            Value::Bool(true),
            packed_array(),
        ],
        include_null,
    )
}

/// `getInvalidObjectValues()`.
pub fn invalid_object_values(include_null: bool) -> Vec<Value> {
    with_null(
        vec![
            Value::Int(123),
            Value::Float(3.14),
            Value::from("foo"),
            Value::Bool(true),
            Value::Array(PhpArray::new()),
            std_class(),
        ],
        include_null,
    )
}

/// `getInvalidDocumentCodecValues()`: the last one is a codec that is not a
/// document codec.
pub fn invalid_document_codec_values() -> Vec<Value> {
    let mut values = invalid_object_values(false);
    values.push(EncoderObject::new("Codec", NoEncoder).object());
    values
}

/// `$this->createStub(Encoder::class)`.
pub struct NoEncoder;

impl Encoder for NoEncoder {
    fn can_encode(&self, _value: &Value) -> bool {
        false
    }

    fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        Ok(value.clone())
    }
}

/// `getInvalidHintValues()`.
pub fn invalid_hint_values() -> Vec<Value> {
    vec![
        Value::Int(123),
        Value::Float(3.14),
        Value::Bool(true),
        packed_array(),
    ]
}

/// `getInvalidIntegerValues()`.
pub fn invalid_integer_values(include_null: bool) -> Vec<Value> {
    with_null(
        vec![
            Value::Float(3.14),
            Value::from("foo"),
            Value::Bool(true),
            Value::Array(PhpArray::new()),
            std_class(),
        ],
        include_null,
    )
}

/// The scalars, `[]` and `stdClass` every object check rejects.
fn invalid_scalars() -> Vec<Value> {
    vec![
        Value::Int(123),
        Value::Float(3.14),
        Value::from("foo"),
        Value::Bool(true),
        Value::Array(PhpArray::new()),
        std_class(),
    ]
}

/// `getInvalidReadConcernValues()`.
pub fn invalid_read_concern_values(include_null: bool) -> Vec<Value> {
    let mut values = invalid_scalars();
    values.extend([read_preference(), write_concern()]);
    with_null(values, include_null)
}

/// `getInvalidReadPreferenceValues()`.
pub fn invalid_read_preference_values(include_null: bool) -> Vec<Value> {
    let mut values = invalid_scalars();
    values.extend([read_concern(), write_concern()]);
    with_null(values, include_null)
}

/// `getInvalidSessionValues()`.
pub fn invalid_session_values(include_null: bool) -> Vec<Value> {
    let mut values = invalid_scalars();
    values.extend([read_concern(), read_preference(), write_concern()]);
    with_null(values, include_null)
}

/// `getInvalidStringValues()`.
pub fn invalid_string_values(include_null: bool) -> Vec<Value> {
    with_null(
        vec![
            Value::Int(123),
            Value::Float(3.14),
            Value::Bool(true),
            Value::Array(PhpArray::new()),
            std_class(),
        ],
        include_null,
    )
}

/// `getInvalidWriteConcernValues()`.
pub fn invalid_write_concern_values(include_null: bool) -> Vec<Value> {
    let mut values = invalid_scalars();
    values.extend([read_concern(), read_preference()]);
    with_null(values, include_null)
}

/// `getInvalidUpdateValues()`.
pub fn invalid_update_values() -> Vec<Value> {
    vec![
        Value::Int(123),
        Value::Float(3.14),
        Value::from("foo"),
        Value::Bool(true),
    ]
}

/// `createOptionDataProvider()`: one options array per invalid value.
pub fn option_data_provider(options: Vec<(&str, Vec<Value>)>) -> Vec<PhpArray> {
    options
        .into_iter()
        .flat_map(|(name, values)| {
            values
                .into_iter()
                .map(move |value| PhpArray::from_iter([(name, value)]))
        })
        .collect()
}

/// `provideInvalidDatabaseAndCollectionNames()`.
pub const fn invalid_database_and_collection_names() -> [(&'static str, &'static str); 3] {
    [
        ("foo.bar", "coll"),
        ("foo\0bar", "coll"),
        ("db", "foo\0bar"),
    ]
}

/// `$this->expectException($class)`: `result` is an error of `class` (or
/// a subclass).
#[track_caller]
pub fn expect_exception<T: Debug>(result: Result<T, Thrown>, class: &str) -> Thrown {
    match result {
        Ok(value) => panic!("expected {class}, got {value:?}"),
        Err(thrown) => {
            assert!(
                is_a(&thrown.class, class),
                "expected {class}, got {}: {}",
                thrown.class,
                thrown.message.to_string_lossy()
            );
            thrown
        }
    }
}

/// `expectException()` and `expectExceptionMessage()` (a substring).
#[track_caller]
pub fn expect_exception_message<T: Debug>(
    result: Result<T, Thrown>,
    class: &str,
    message: &str,
) -> Thrown {
    let thrown = expect_exception(result, class);
    let actual = thrown.message.to_string_lossy();
    assert!(
        actual.contains(message),
        "expected message containing {message:?}, got {actual:?}"
    );
    thrown
}

/// The library's and the extension's exception hierarchies, and the
/// built-in classes.
pub fn is_a(class: &str, parent: &str) -> bool {
    exception::is_a(class, parent) || driver_exception::is_a(class, parent)
}

/// `MongoDB\Exception\InvalidArgumentException`.
pub const INVALID_ARGUMENT: &str = "MongoDB\\Exception\\InvalidArgumentException";

/// `MongoDB\Driver\Exception\InvalidArgumentException`.
pub const DRIVER_INVALID_ARGUMENT: &str = "MongoDB\\Driver\\Exception\\InvalidArgumentException";

/// `TypeError`.
pub const TYPE_ERROR: &str = "TypeError";

/// `assertEquals()`: PHP's `==`.
#[track_caller]
pub fn assert_equals(expected: &Value, actual: &Value) {
    assert!(
        loose_equals(expected, actual),
        "expected {expected:?}\n  actual {actual:?}"
    );
}

/// `static::getUri()`: `MONGODB_URI`, when the server tests run.
pub fn uri() -> Option<String> {
    env::var("MONGODB_URI").ok().filter(|uri| !uri.is_empty())
}

/// The manager of a functional test, or `None` (the test is skipped)
/// without `MONGODB_URI`.
pub fn manager() -> Option<Manager> {
    let uri = uri()?;
    Some(Manager::new(Some(&uri), &PhpArray::new()).expect("MONGODB_URI is a connection string"))
}

/// The `skip` notice of a functional test without a server.
pub fn skipped(test: &str) {
    eprintln!("{test}: skipped, MONGODB_URI is not set");
}

/// `new BSONDocument($array)`.
pub fn bson_document(array: PhpArray) -> Value {
    BsonDocument::new(array).object()
}

/// `new BSONArray($array)`.
pub fn bson_array(array: PhpArray) -> Value {
    BsonArray::new(array).object()
}

/// `Document::fromPHP($array)`.
pub fn document(array: PhpArray) -> Value {
    Document::from_php(&Value::Array(array))
        .expect("an array is a BSON document")
        .object()
}

/// `PackedArray::fromPHP($list)`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "a cast of the data providers, as `object()` and `document()`"
)]
pub fn packed(list: PhpArray) -> Value {
    PackedArray::from_php(&list)
        .expect("a list is a BSON array")
        .object()
}

/// `provideReplacementDocuments()`.
pub fn replacement_documents() -> Vec<Value> {
    vec![
        Value::Array(php_array!["x" => 1_i64]),
        object(php_array!["x" => 1_i64]),
        bson_document(php_array!["x" => 1_i64]),
        document(php_array!["x" => 1_i64]),
        Value::Array(PhpArray::new()),
        object(PhpArray::new()),
        bson_document(PhpArray::new()),
        document(PhpArray::new()),
    ]
}

/// `['$set' => ['x' => 1]]`.
pub fn set_x() -> PhpArray {
    php_array!["$set" => php_array!["x" => 1_i64]]
}

/// `provideUpdateDocuments()`.
pub fn update_documents() -> Vec<Value> {
    vec![
        Value::Array(set_x()),
        object(set_x()),
        bson_document(set_x()),
        document(set_x()),
    ]
}

/// `provideUpdatePipelines()`.
pub fn update_pipelines() -> Vec<Value> {
    let pipeline = || PhpArray::list([Value::Array(set_x())]);
    vec![
        Value::Array(pipeline()),
        bson_array(pipeline()),
        packed(pipeline()),
    ]
}

/// `provideEmptyUpdatePipelines()`.
pub fn empty_update_pipelines() -> Vec<Value> {
    let mut pipelines = vec![Value::Array(PhpArray::new())];
    pipelines.extend(empty_update_pipelines_excluding_array());
    pipelines
}

/// `provideEmptyUpdatePipelinesExcludingArray()`.
pub fn empty_update_pipelines_excluding_array() -> Vec<Value> {
    vec![bson_array(PhpArray::new()), packed_array()]
}

/// The `array|object` argument check over `provideInvalidDocumentValues()`:
/// a `PackedArray` is an `InvalidArgumentException`, a scalar PHP's
/// `TypeError`.
#[track_caller]
pub fn document_argument_checks<T: Debug>(construct: impl Fn(&Value) -> Result<T, Thrown>) {
    for value in invalid_document_values(false) {
        let class = if matches!(&value, Value::Object(_)) {
            INVALID_ARGUMENT
        } else {
            TYPE_ERROR
        };
        expect_exception(construct(&value), class);
    }
}

/// `testConstructorOptionTypeChecks()`: each options array is rejected
/// with an `InvalidArgumentException`.
#[track_caller]
pub fn option_type_checks<T: Debug>(
    options: Vec<(&str, Vec<Value>)>,
    construct: impl Fn(&PhpArray) -> Result<T, Thrown>,
) {
    for options in option_data_provider(options) {
        expect_exception(construct(&options), INVALID_ARGUMENT);
    }
}

/// `(object) ['x' => 1]`-style documents in an expected command.
pub fn obj(array: PhpArray) -> Value {
    object(array)
}

/// The expected command document as a value.
#[track_caller]
pub fn assert_command(expected: PhpArray, actual: PhpArray) {
    assert_equals(&Value::Array(expected), &Value::Array(actual));
}

/// `$value[$offset]` on an array or an `ArrayAccess` object.
#[track_caller]
pub fn at(value: &Value, offset: impl Into<Value>) -> Value {
    let offset = offset.into();
    match value {
        Value::Array(array) => array
            .get(
                &php2rs_compatibility_tools::value::Key::from_value(&offset).expect("an array key"),
            )
            .cloned()
            .expect("the offset exists"),
        Value::Object(object) => object
            .offset_get(&offset)
            .expect("ArrayAccess")
            .expect("offsetGet() does not throw"),
        other => panic!("{other:?} has no offsets"),
    }
}

/// `$a === $b`.
pub fn same(a: &Value, b: &Value) -> bool {
    a.identical(b)
}

/// `json_encode($value, JSON_THROW_ON_ERROR)`.
pub fn json_encode(value: &Value) -> String {
    json::encode(value, json::JSON_THROW_ON_ERROR, 512)
        .expect("encodable")
        .json
        .expect("JSON")
}

/// `UncloneableObject`: a class whose `__clone()` is private.
#[derive(Debug)]
pub struct UncloneableObject;

impl php2rs_compatibility_tools::value::PhpObject for UncloneableObject {
    fn class(&self) -> &'static str {
        "MongoDB\\Tests\\UncloneableObject"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// `new UncloneableObject()`.
pub fn uncloneable() -> Value {
    Value::new_object(UncloneableObject)
}

/// `$this->assertArrayHasKey($key, $arrayAccess)`.
#[track_caller]
pub fn assert_has_key(
    object: &dyn php2rs_compatibility_tools::value::PhpObject,
    key: &str,
    expected: bool,
) {
    let exists = object
        .offset_exists(&Value::from(key))
        .expect("ArrayAccess")
        .expect("offsetExists() does not throw");
    assert_eq!(expected, exists, "offset {key:?}");
}

/// The `BadMethodCallException` of an immutable model's `offsetSet()` or
/// `offsetUnset()`.
#[track_caller]
pub fn assert_immutable(result: Option<Result<(), Thrown>>, class: &str) {
    let thrown = result.expect("ArrayAccess").expect_err("immutable");
    assert!(
        is_a(&thrown.class, "BadMethodCallException"),
        "{}",
        thrown.class
    );
    assert_eq!(
        format!("{class} is immutable"),
        thrown.message.to_string_lossy()
    );
}

/// A functional test's server and collection (`FunctionalTestCase`): the
/// collection is dropped first, with a majority write concern.
pub struct Functional {
    pub manager: Manager,
    pub database: String,
    pub collection: String,
}

/// `setUp()` of a functional test, or `None` (skipped) without
/// `MONGODB_URI`. `test` names the collection, so parallel tests do not
/// share one.
pub fn functional(test: &str) -> Option<Functional> {
    functional_in(&database_name(), test)
}

/// `functional()` in the database `database`: the tests that drop their
/// database have one each, as the tests run in parallel.
pub fn functional_in(database: &str, test: &str) -> Option<Functional> {
    let Some(uri) = uri() else {
        skipped(test);
        return None;
    };
    let name = collection_name(test);
    let manager = Manager::new(Some(&uri), &php_array!["appName" => app_name(&name)])
        .expect("MONGODB_URI is a connection string");
    let fixture = Functional {
        manager,
        database: database.to_owned(),
        collection: collection_name(test),
    };
    fixture.drop_collection(&fixture.collection);
    Some(fixture)
}

impl Functional {
    /// `new Collection($this->manager, $databaseName, $collectionName)`.
    pub fn collection(&self) -> Collection {
        Collection::new(
            self.manager.clone(),
            &self.database,
            &self.collection,
            &PhpArray::new(),
        )
        .expect("a valid namespace")
    }

    /// `new Database($this->manager, $databaseName)`.
    pub fn database(&self) -> Database {
        Database::new(self.manager.clone(), &self.database, &PhpArray::new())
            .expect("a valid database name")
    }

    /// `getNamespace()`.
    pub fn namespace(&self) -> String {
        format!("{}.{}", self.database, self.collection)
    }

    /// `new WriteConcern(WriteConcern::MAJORITY)` options.
    pub fn majority() -> PhpArray {
        php_array![
            "writeConcern" => WriteConcern::new(&Value::from("majority"), None, None)
                .expect("majority is valid")
                .object(),
        ]
    }

    /// `dropCollection($databaseName, $collectionName)`.
    pub fn drop_collection(&self, collection: &str) {
        DropCollection::new(&self.database, collection, &Self::majority())
            .expect("valid options")
            .execute(&self.manager)
            .expect("the collection is dropped");
    }

    /// `createFixtures($n)`: documents `{_id: i, x: ii}`.
    pub fn create_fixtures(&self, n: i64) {
        let mut bulk = BulkWrite::new(&php_array!["ordered" => true]).unwrap();
        for i in 1..=n {
            let x: i64 = format!("{i}{i}").parse().unwrap();
            bulk.insert(&Value::Array(php_array!["_id" => i, "x" => x]))
                .unwrap();
        }
        let result = self
            .manager
            .execute_bulk_write(&self.namespace(), &bulk, &PhpArray::new())
            .unwrap();
        assert_eq!(n, result.inserted_count().unwrap());
    }

    /// The documents of the collection, `find()` with the default type
    /// map.
    pub fn find(&self) -> Vec<Value> {
        self.collection()
            .find(&Value::Array(PhpArray::new()), &PhpArray::new())
            .unwrap()
            .to_array()
            .unwrap()
    }
}

/// `assertSameDocuments()`: each document's relaxed extended JSON.
#[track_caller]
pub fn assert_same_documents(expected: &[Value], actual: &[Value]) {
    let json = |documents: &[Value]| -> Vec<String> {
        documents
            .iter()
            .map(|document| {
                Document::from_php(document)
                    .expect("a document")
                    .to_relaxed_extended_json()
            })
            .collect()
    };
    assert_eq!(json(expected), json(actual));
}

/// `assertSameDocument()`.
#[track_caller]
pub fn assert_same_document(expected: &Value, actual: &Value) {
    assert_same_documents(slice::from_ref(expected), slice::from_ref(actual));
}

/// `$this->assertInstanceOf($class, $value)`.
#[track_caller]
pub fn assert_instance_of(class: &str, value: &Value) {
    match value {
        Value::Object(object) => assert!(
            object.class() == class || object.instance_of(class),
            "expected {class}, got {}",
            object.class()
        ),
        other => panic!("expected {class}, got {other:?}"),
    }
}

/// The `LogicException` of a count of an unacknowledged write.
#[track_caller]
pub fn assert_unacknowledged<T: Debug>(result: Result<T, Thrown>) {
    expect_exception_message(
        result,
        "MongoDB\\Driver\\Exception\\LogicException",
        " should not be called for an unacknowledged write result",
    );
}

/// `ObjectId::class`.
pub const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";

impl Functional {
    /// `createFixtures($n)` of the find tests: `TestObject::createDocument()`,
    /// `{_id: i, x: {foo: 'bar'}}`.
    pub fn create_test_objects(&self, n: i64) {
        let mut bulk = BulkWrite::new(&php_array!["ordered" => true]).unwrap();
        for i in 1..=n {
            bulk.insert(&Value::Array(
                php_array!["_id" => i, "x" => php_array!["foo" => "bar"]],
            ))
            .unwrap();
        }
        self.manager
            .execute_bulk_write(&self.namespace(), &bulk, &PhpArray::new())
            .unwrap();
    }
}

/// `new WriteConcern(0)` options.
pub fn unacknowledged() -> PhpArray {
    php_array![
        "writeConcern" => WriteConcern::new(&Value::Int(0), None, None).unwrap().object(),
    ]
}

impl Functional {
    /// The indexes of the collection (`ListIndexes`).
    pub fn indexes(&self) -> Vec<IndexInfo> {
        ListIndexes::new(&self.database, &self.collection, &PhpArray::new())
            .unwrap()
            .execute(&self.manager)
            .unwrap()
    }

    /// `assertIndexExists($name, $callback)`: the index's info.
    #[track_caller]
    pub fn assert_index_exists(&self, name: &str) -> IndexInfo {
        self.indexes()
            .into_iter()
            .find(|index| index.name() == name)
            .unwrap_or_else(|| panic!("Index {name} does not exist"))
    }

    /// `CreateIndexes` of `indexes`: the created names.
    pub fn create_indexes(&self, indexes: Vec<PhpArray>) -> Vec<String> {
        CreateIndexes::new(
            &self.database,
            &self.collection,
            &PhpArray::list(indexes.into_iter().map(Value::Array)),
            &PhpArray::new(),
        )
        .unwrap()
        .execute(&self.manager)
        .unwrap()
    }
}

impl Functional {
    /// `InsertOne` of `{x: 1}`.
    pub fn insert_x1(&self) {
        let result = InsertOne::new(
            &self.database,
            &self.collection,
            &Value::Array(php_array!["x" => 1_i64]),
            &PhpArray::new(),
        )
        .unwrap()
        .execute(&self.manager)
        .unwrap();
        assert_eq!(1, result.inserted_count().unwrap());
    }

    /// `DropDatabase` of the test's database.
    pub fn drop_database(&self) {
        DropDatabase::new(&self.database, &PhpArray::new())
            .unwrap()
            .execute(&self.manager)
            .unwrap();
    }
}

/// The database of a test that drops it.
pub fn own_database(test: &str) -> String {
    format!("{}_{test}", database_name())
}

impl Functional {
    /// The collection names of the test's database.
    pub fn collection_names(&self) -> Vec<String> {
        ListCollectionNames::new(&self.database, &PhpArray::new())
            .unwrap()
            .execute(&self.manager)
            .unwrap()
    }

    /// `assertCollectionExists()` / `assertCollectionDoesNotExist()`.
    #[track_caller]
    pub fn assert_collection_exists(&self, collection: &str, exists: bool) {
        assert_eq!(
            exists,
            self.collection_names()
                .iter()
                .any(|name| name == collection),
            "collection {collection}"
        );
    }
}

/// A PHP value from JSON with single quotes: objects are arrays, and the
/// string `?N` is the value `values[N]`.
#[track_caller]
pub fn jv(text: &str, values: &[Value]) -> Value {
    let json = text.replace('\'', "\"");
    let decoded = json::decode_assoc(json.as_bytes(), 512, false).expect("the JSON of a test");
    substitute(&decoded, values)
}

/// [`jv`] without values.
#[track_caller]
pub fn j(text: &str) -> Value {
    jv(text, &[])
}

/// [`j`] for an array argument, such as options.
#[track_caller]
pub fn ja(text: &str) -> PhpArray {
    jav(text, &[])
}

/// [`jv`] for an array argument.
#[track_caller]
pub fn jav(text: &str, values: &[Value]) -> PhpArray {
    match jv(text, values) {
        Value::Array(array) => array,
        other => panic!("{other:?} is not an array"),
    }
}

/// [`j`] with `stdClass` objects.
#[track_caller]
pub fn jo(text: &str) -> Value {
    json::decode_object(text.replace('\'', "\"").as_bytes(), 512, false)
        .expect("the JSON of a test")
}

fn substitute(value: &Value, values: &[Value]) -> Value {
    match value {
        Value::Array(array) => Value::Array(
            array
                .iter()
                .map(|(key, value)| (key.clone(), substitute(value, values)))
                .collect(),
        ),
        Value::String(text) => text
            .to_str()
            .and_then(|text| text.strip_prefix('?')?.parse::<usize>().ok())
            .map_or_else(|| value.clone(), |index| values[index].clone()),
        other => other.clone(),
    }
}

/// `$object->a->b[0]`: the property or the element at the end of `path`.
pub fn get(value: &Value, path: &str) -> Option<Value> {
    path.split('.').try_fold(value.clone(), |value, name| {
        let key = name.parse().map_or_else(|_| Key::from(name), Key::Int);
        match &value {
            Value::Array(array) => array.get(&key).cloned(),
            Value::Object(object) => object
                .property(name.as_bytes())
                .or_else(|| object.offset_get(&key.to_value())?.ok()),
            _ => None,
        }
    })
}

/// The events of one command.
pub struct ObservedCommand {
    pub started: CommandStartedEvent,
    pub succeeded: Option<CommandSucceededEvent>,
    pub failed: Option<CommandFailedEvent>,
}

impl ObservedCommand {
    /// `$event['started']->getCommand()`.
    pub fn command(&self) -> Value {
        self.started.command().unwrap()
    }

    /// The value at `path` in the command.
    pub fn at(&self, path: &str) -> Option<Value> {
        get(&self.command(), path)
    }
}

/// `CommandObserver`.
#[derive(Default)]
struct CommandObserver(Mutex<Vec<ObservedCommand>>);

impl CommandSubscriber for CommandObserver {
    fn command_started(&self, event: &CommandStartedEvent) -> Result<(), Thrown> {
        self.0.lock().unwrap().push(ObservedCommand {
            started: event.clone(),
            succeeded: None,
            failed: None,
        });
        Ok(())
    }

    fn command_succeeded(&self, event: &CommandSucceededEvent) -> Result<(), Thrown> {
        for command in &mut *self.0.lock().unwrap() {
            if command.started.request_id() == event.request_id() {
                command.succeeded = Some(event.clone());
            }
        }
        Ok(())
    }

    fn command_failed(&self, event: &CommandFailedEvent) -> Result<(), Thrown> {
        for command in &mut *self.0.lock().unwrap() {
            if command.started.request_id() == event.request_id() {
                command.failed = Some(event.clone());
            }
        }
        Ok(())
    }
}

/// `(new CommandObserver())->observe($execution)`: the commands that
/// `execution` ran.
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
pub fn observe(execution: impl FnOnce()) -> Vec<ObservedCommand> {
    let observer = Arc::new(CommandObserver::default());
    let subscriber: Subscriber = observer.clone();
    add_subscriber(subscriber.clone());
    execution();
    remove_subscriber(&subscriber);
    std::mem::take(&mut *observer.0.lock().unwrap())
}

impl Functional {
    /// `$this->createSession()` as an option.
    pub fn session(&self) -> Value {
        Value::new_object(self.manager.start_session(&PhpArray::new()).unwrap())
    }

    /// The version of the server: `[major, minor]`.
    pub fn server_version(&self) -> (i64, i64) {
        let info = self.command("admin", &j("{'buildInfo': 1}"));
        let Some(Value::Array(version)) = get(&info, "versionArray") else {
            panic!("no versionArray")
        };
        let part = |index| match version.get(&Key::Int(index)) {
            Some(Value::Int(part)) => *part,
            _ => panic!("no version"),
        };
        (part(0), part(1))
    }

    /// `skipIfServerVersion('<', ...)`: prints a notice and is `true` when
    /// the server is older.
    pub fn is_older_than(&self, major: i64, minor: i64) -> bool {
        let older = self.server_version() < (major, minor);
        if older {
            eprintln!("skipped: the server is older than {major}.{minor}");
        }
        older
    }

    /// The first document of a command's reply.
    #[track_caller]
    pub fn command(&self, database: &str, command: &Value) -> Value {
        DatabaseCommand::new(database, command, &PhpArray::new())
            .unwrap()
            .execute(&self.manager)
            .unwrap()
            .to_array()
            .unwrap()
            .remove(0)
    }

    /// `$this->createCollection($databaseName, $collectionName, $options)`
    /// with a majority write concern.
    pub fn create_collection(&self, options: &PhpArray) {
        let mut options = options.clone();
        for (key, value) in &Self::majority() {
            options.insert(key.clone(), value.clone());
        }
        CreateCollection::new(&self.database, &self.collection, &options)
            .unwrap()
            .execute(&self.manager)
            .unwrap();
    }

    /// `assertCollectionCount($namespace, $count)`.
    #[track_caller]
    pub fn assert_collection_count(&self, count: i64) {
        let command = php_array!["count" => self.collection.as_str()];
        let reply = self.command(&self.database, &Value::Array(command));
        assert_equals(&Value::Int(count), &get(&reply, "n").unwrap());
    }

    /// Inserts `documents` with the driver.
    pub fn insert(&self, documents: &[Value]) {
        let mut bulk = BulkWrite::new(&PhpArray::new()).unwrap();
        for document in documents {
            bulk.insert(document).unwrap();
        }
        self.manager
            .execute_bulk_write(&self.namespace(), &bulk, &PhpArray::new())
            .unwrap();
    }
}

/// `$this->assertTrue($value)` for an option in a command.
#[track_caller]
#[expect(
    clippy::needless_pass_by_value,
    reason = "a call gives a temporary value"
)]
pub fn assert_is_true(value: Option<Value>) {
    assert!(matches!(value, Some(Value::Bool(true))), "{value:?}");
}

/// `provideFilterDocuments()`: the filters and the document of each.
pub fn filter_documents() -> Vec<(Value, Value)> {
    let text = "{'x': 1}";
    [
        j(text),
        jo(text),
        bson_document(ja(text)),
        document(ja(text)),
    ]
    .into_iter()
    .map(|filter| (filter, jo(text)))
    .collect()
}

/// Fail points belong to the server: the tests that use them run one at a
/// time.
pub fn fail_point_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let lock = LOCK.lock();
    #[expect(
        clippy::disallowed_methods,
        reason = "a failed test leaves nothing in the lock"
    )]
    lock.unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Functional {
    /// `configureFailPoint()` of `failCommand`, for the commands of this
    /// fixture's manager: `mode`, and `data` with `failCommands`.
    #[track_caller]
    pub fn fail_command(&self, mode: &Value, data: &PhpArray) {
        let mut data = data.clone();
        data.insert("appName", Value::from(app_name(&self.collection)));
        self.command(
            "admin",
            &jv(
                "{'configureFailPoint': 'failCommand', 'mode': '?0', 'data': '?1'}",
                &[mode.clone(), Value::Array(data)],
            ),
        );
    }
}

impl Functional {
    /// `disableFailPoints()`.
    pub fn disable_fail_point(&self) {
        self.command(
            "admin",
            &j("{'configureFailPoint': 'failCommand', 'mode': 'off'}"),
        );
    }
}

impl Functional {
    /// `createTestClient()`: a client that the fail points of this fixture
    /// apply to.
    pub fn client(&self, uri_options: &PhpArray) -> Client {
        let options = with(
            uri_options,
            "appName",
            Value::from(app_name(&self.collection)),
        );
        Client::new(uri().as_deref(), &options, &PhpArray::new()).unwrap()
    }
}

/// The application name of a test's manager: at most 128 bytes.
pub fn app_name(collection: &str) -> &str {
    collection.get(..100).unwrap_or(collection)
}

/// `assertMatchesDocument()`: `actual` has the fields of `expected`, and
/// can have more.
#[track_caller]
pub fn assert_matches_document(expected: &Value, actual: &Value) {
    assert!(
        matches_document(expected, actual),
        "expected {expected:?}\n  actual {actual:?}"
    );
}

fn matches_document(expected: &Value, actual: &Value) -> bool {
    let fields = |value: &Value| match value {
        Value::Array(_) => Some(to_array(value)),
        Value::Object(object) => (object.instance_of("ArrayObject")
            || object.class() == "stdClass")
            .then(|| to_array(value)),
        _ => None,
    };
    match (fields(expected), fields(actual)) {
        (Some(expected), Some(actual)) => expected.iter().all(|(key, value)| {
            actual
                .get(key)
                .is_some_and(|actual| matches_document(value, actual))
        }),
        _ => loose_equals(expected, actual),
    }
}

/// Runs `operation` with `options` and gives its command, the last
/// one that it sent; `None` when the test is skipped.
#[track_caller]
fn option_command(
    test: &str,
    options: impl FnOnce(&Functional) -> PhpArray,
    operation: impl FnOnce(&Functional, &PhpArray) -> Result<(), Thrown>,
) -> Option<ObservedCommand> {
    let fixture = functional(test)?;
    let options = options(&fixture);
    let mut result = Ok(());
    let mut commands = observe(|| result = operation(&fixture, &options));
    result.unwrap();
    Some(commands.pop().expect("a command"))
}

/// `testSessionOption()`: the command has an `lsid`.
#[track_caller]
pub fn session_option(
    test: &str,
    operation: impl FnOnce(&Functional, &PhpArray) -> Result<(), Thrown>,
) {
    let options = |fixture: &Functional| php_array!["session" => fixture.session()];
    if let Some(command) = option_command(test, options, operation) {
        assert!(command.at("lsid").is_some());
    }
}

/// `testDefaultReadConcernIsOmitted()`.
#[track_caller]
pub fn default_read_concern_is_omitted(
    test: &str,
    operation: impl FnOnce(&Functional, &PhpArray) -> Result<(), Thrown>,
) {
    let options = |_: &Functional| php_array!["readConcern" => ReadConcern::new(None).object()];
    if let Some(command) = option_command(test, options, operation) {
        assert!(command.at("readConcern").is_none());
    }
}

/// `testDefaultWriteConcernIsOmitted()`: `new WriteConcern(-2)`.
#[track_caller]
pub fn default_write_concern_is_omitted(
    test: &str,
    operation: impl FnOnce(&Functional, &PhpArray) -> Result<(), Thrown>,
) {
    let options = |_: &Functional| {
        let write_concern = WriteConcern::new(&Value::Int(-2), None, None).unwrap();
        php_array!["writeConcern" => write_concern.object()]
    };
    if let Some(command) = option_command(test, options, operation) {
        assert!(command.at("writeConcern").is_none());
    }
}

/// `testBypassDocumentValidationSetWhenTrue()` and
/// `testBypassDocumentValidationUnsetWhenFalse()`.
#[track_caller]
pub fn bypass_document_validation(
    test: &str,
    bypass: bool,
    operation: impl FnOnce(&Functional, &PhpArray) -> Result<(), Thrown>,
) {
    let options = |_: &Functional| php_array!["bypassDocumentValidation" => bypass];
    if let Some(command) = option_command(test, options, operation) {
        let value = command.at("bypassDocumentValidation");
        if bypass {
            assert_is_true(value);
        } else {
            assert!(value.is_none());
        }
    }
}

/// An option that must be `true` in the command.
#[track_caller]
pub fn boolean_option(
    test: &str,
    name: &str,
    operation: impl FnOnce(&Functional, &PhpArray) -> Result<(), Thrown>,
) {
    let options = |_: &Functional| PhpArray::from_iter([(name, Value::Bool(true))]);
    if let Some(command) = option_command(test, options, operation) {
        assert_is_true(command.at(name));
    }
}

/// `testFilterDocuments()`: the value at `path` in the command for each of
/// `provideFilterDocuments()`.
#[track_caller]
pub fn filter_documents_are_sent(
    test: &str,
    path: &str,
    operation: impl Fn(&Functional, &Value) -> Result<(), Thrown>,
) {
    documents_are_sent(test, path, &filter_documents(), operation);
}

/// The value at `path` in the command for each document of `documents`,
/// with the expected value.
#[track_caller]
pub fn documents_are_sent(
    test: &str,
    path: &str,
    documents: &[(Value, Value)],
    operation: impl Fn(&Functional, &Value) -> Result<(), Thrown>,
) {
    for (document, expected) in documents {
        let Some(command) = option_command(
            test,
            |_| PhpArray::new(),
            |fixture, _| operation(fixture, document),
        ) else {
            return;
        };
        assert_equals(expected, &command.at(path).expect("the document"));
    }
}

/// `provideReplacementDocuments()`, `provideUpdateDocuments()` and
/// `provideUpdatePipelines()`, each with the document in the command.
pub fn update_and_replacement_documents() -> Vec<(Value, Value)> {
    let set = "{'$set': {'x': 1}}";
    let expected = [
        (replacement_documents(), ["{'x': 1}", "{}"]),
        (update_documents(), [set, set]),
        (
            update_pipelines(),
            ["[{'$set': {'x': 1}}]", "[{'$set': {'x': 1}}]"],
        ),
    ];
    expected
        .into_iter()
        .flat_map(|(documents, [first, others])| {
            documents
                .into_iter()
                .enumerate()
                .map(move |(index, document)| {
                    (document, jo(if index < 4 { first } else { others }))
                })
        })
        .collect()
}

/// `$options + [$name => $value]`.
pub fn with(options: &PhpArray, name: &str, value: Value) -> PhpArray {
    let mut options = options.clone();
    options.insert(name, value);
    options
}

/// `testReadPreferenceWithinTransaction()`: a read of the documents 1 and
/// 2 in the transaction that inserted them.
#[track_caller]
pub fn read_in_transaction(
    test: &str,
    read: impl FnOnce(&Functional, &PhpArray) -> Result<ResultCursor, Thrown>,
) {
    let Some(fixture) = functional(test) else {
        return;
    };
    fixture.create_collection(&PhpArray::new());
    let session_object = fixture.session();
    let session: &Session = session_object.as_object().unwrap().downcast_ref().unwrap();
    session.start_transaction(&PhpArray::new()).unwrap();
    let mut bulk = BulkWrite::new(&PhpArray::new()).unwrap();
    for id in 1..=3 {
        bulk.insert(&TestObject::document(id)).unwrap();
    }
    let in_session = php_array!["session" => session_object.clone()];
    fixture
        .manager
        .execute_bulk_write(&fixture.namespace(), &bulk, &in_session)
        .unwrap();
    let options = with(&in_session, "readPreference", read_preference());
    let documents = read(&fixture, &options).unwrap().to_array().unwrap();
    assert_same_documents(
        &[
            j("{'_id': 1, 'x': {'foo': 'bar'}}"),
            j("{'_id': 2, 'x': {'foo': 'bar'}}"),
        ],
        &documents,
    );
    session.commit_transaction().unwrap();
}

/// `assertEquals([TestObject::createDecodedForFixture($id), ...], ...)`.
#[track_caller]
pub fn assert_decoded(ids: &[i64], actual: &[Value]) {
    let expected = ids.iter().map(|id| TestObject::decoded(*id).object());
    assert_equals(
        &Value::Array(PhpArray::list(expected)),
        &Value::Array(PhpArray::list(actual.iter().cloned())),
    );
}

/// The document that `TestDocumentCodec` makes from `TestObject::fixture($id)`.
pub fn encoded_fixture(id: i64) -> Value {
    let x = jo("{'foo': 'bar'}");
    object(jav(
        "{'_id': '?0', 'x': '?1', 'encoded': true}",
        &[Value::Int(id), x],
    ))
}

/// `testCodecRejectsInvalidDocuments()`: the codec cannot encode an array.
#[track_caller]
pub fn rejects_unencodable_values<T: Debug>(
    construct: impl FnOnce(&PhpArray) -> Result<T, Thrown>,
) {
    expect_exception_message(
        construct(&php_array!["codec" => test_document_codec()]),
        "MongoDB\\Exception\\UnsupportedValueException",
        "Could not encode value of type \"array\".",
    );
}

/// A manager for tests that connect to no server.
pub fn unconnected_manager() -> Manager {
    Manager::new(None, &PhpArray::new()).expect("the default URI is valid")
}

/// The options of the `withOptions()` tests.
pub fn stub_options() -> PhpArray {
    let majority = WriteConcern::new(&Value::from(WriteConcern::MAJORITY), None, None);
    php_array![
        "builderEncoder" => EncoderObject::new("Encoder", NoEncoder).object(),
        "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
        "readPreference" => ReadPreference::new(ReadPreference::SECONDARY_PREFERRED)
            .unwrap()
            .object(),
        "typeMap" => php_array!["root" => "array"],
        "writeConcern" => majority.unwrap().object(),
    ]
}

/// Each option is the same value in a `__debugInfo()`.
#[track_caller]
pub fn assert_same_options(options: &PhpArray, debug: &PhpArray) {
    for (name, value) in options {
        assert!(same(value, debug.get(name).unwrap()), "{name:?}");
    }
}

/// The private property `autoEncryptionEnabled` is `true`.
#[track_caller]
pub fn assert_auto_encryption_enabled(object: &impl Debug) {
    assert!(format!("{object:?}").contains("auto_encryption_enabled: true"));
}

/// `$this->assertSame($manager, $debug['manager'])`.
#[track_caller]
pub fn assert_same_manager(manager: &Manager, debug: &PhpArray) {
    let Some(Value::Object(object)) = debug.get(&Key::from("manager")) else {
        panic!("no manager")
    };
    assert!(object.downcast_ref::<Manager>().unwrap().is_same(manager));
}
