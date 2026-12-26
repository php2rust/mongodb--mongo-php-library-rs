//! The shared helpers of the upstream `TestCase` and
//! `FunctionalTestCase`: invalid values for the option type checks, the
//! database and collection names, and the server the functional tests
//! run against (`MONGODB_URI`; skipped without it).
//!
//! Upstream: mongodb/mongodb tests/TestCase.php tests/FunctionalTestCase.php

use std::fmt::Debug;
use std::{env, slice};

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, json, php_array};
use php2rs_ext_mongodb::bson::{Document, PackedArray};
use php2rs_ext_mongodb::driver::{BulkWrite, Manager, ReadConcern, ReadPreference, WriteConcern};
use php2rs_ext_mongodb::exception as driver_exception;
use php2rs_mongodb_mongodb::model::{BsonArray, BsonDocument, IndexInfo};
use php2rs_mongodb_mongodb::operation::{
    CreateIndexes, DropCollection, DropDatabase, InsertOne, ListCollectionNames, ListIndexes,
};
use php2rs_mongodb_mongodb::{Collection, exception};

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

/// `getInvalidDocumentCodecValues()`, but the codec stub: this port has no
/// codecs.
pub fn invalid_document_codec_values() -> Vec<Value> {
    invalid_object_values(false)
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
    let Some(manager) = manager() else {
        skipped(test);
        return None;
    };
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
