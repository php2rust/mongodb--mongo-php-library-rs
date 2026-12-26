//! Upstream: mongodb/mongodb tests/Operation/CreateEncryptedCollectionTest.php tests/Operation/DropEncryptedCollectionTest.php tests/Operation/CreateEncryptedCollectionFunctionalTest.php tests/Functions/GetEncryptedFieldsFromServerFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::Binary;
use php2rs_ext_mongodb::driver::ClientEncryption;
use php2rs_mongodb_mongodb::Database;
use php2rs_mongodb_mongodb::operation::{CreateEncryptedCollection, DropEncryptedCollection};

use crate::support::*;

#[test]
fn testCreateConstructorOptionTypeChecks() {
    // 'encryptedFields is required'
    expect_exception(
        CreateEncryptedCollection::new("db", "coll", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
    option_type_checks(
        vec![("encryptedFields", invalid_document_values(false))],
        |options| CreateEncryptedCollection::new("db", "coll", options),
    );
}

#[test]
fn testDropConstructorOptionTypeChecks() {
    // 'encryptedFields is required'
    expect_exception(
        DropEncryptedCollection::new("db", "coll", &PhpArray::new()),
        INVALID_ARGUMENT,
    );
    option_type_checks(
        vec![("encryptedFields", invalid_document_values(false))],
        |options| DropEncryptedCollection::new("db", "coll", options),
    );
}

/// A `ClientEncryption` that gives data keys without a key vault: the
/// operation only needs their ids.
struct DataKeys;

impl ClientEncryption for DataKeys {
    fn create_data_key(&self, kms_provider: &str, _options: &PhpArray) -> Result<Value, Thrown> {
        assert_eq!("local", kms_provider);
        Ok(binary_uuid())
    }
}

fn binary_uuid() -> Value {
    Binary::new([7; 16].as_slice(), i64::from(Binary::TYPE_UUID))
        .unwrap()
        .object()
}

/// `createDataKeys($this->clientEncryption, 'local', null)`.
#[track_caller]
fn create_data_keys(encrypted_fields: &Value) -> Value {
    let options = php_array!["encryptedFields" => encrypted_fields.clone()];
    let fields = CreateEncryptedCollection::new("db", "coll", &options)
        .unwrap()
        .create_data_keys(&DataKeys, "local", None)
        .unwrap();
    Value::Array(fields)
}

/// The array, the object, the `Serializable` and the `Document` of the data
/// providers.
fn inputs(fields: &str) -> [Value; 4] {
    let fields = ja(fields);
    [
        Value::Array(fields.clone()),
        object(fields.clone()),
        bson_document(fields.clone()),
        document(fields),
    ]
}

#[test]
fn testCreateDataKeysNopIfFieldsIsMissing() {
    for input in inputs("{}") {
        assert_eq!(j("[]"), create_data_keys(&input));
    }
}

#[test]
fn testCreateDataKeysNopIfFieldsHasInvalidType() {
    let fields = "{'fields': 'not-an-array'}";
    for input in inputs(fields) {
        assert_eq!(j(fields), create_data_keys(&input));
    }
}

#[test]
fn testCreateDataKeysSkipsNonDocumentFields() {
    let fields = "{'fields': ['not-an-array-or-object']}";
    let [array, object, _, document] = inputs(fields);
    let list = bson_array(ja("['not-an-array-or-object']"));
    let serializable = bson_document(php_array!["fields" => list]);
    for input in [array, object, serializable, document] {
        assert_eq!(j(fields), create_data_keys(&input));
    }
}

const NULL_KEY_ID: &str = "{'path': 'ssn', 'bsonType': 'string', 'keyId': null}";

#[test]
fn testCreateDataKeysDoesNotModifyOriginalEncryptedFieldsOption() {
    let field = jo(NULL_KEY_ID);
    let fields = obj(php_array!["fields" => PhpArray::list([field.clone()])]);
    let modified = create_data_keys(&fields);
    assert_equals(&jo(NULL_KEY_ID), &field);
    let unchanged = obj(php_array!["fields" => PhpArray::list([field])]);
    assert_equals(&unchanged, &fields);
    assert_equals(&binary_uuid(), &get(&modified, "fields.0.keyId").unwrap());
}

#[test]
fn testEncryptedFieldsDocuments() {
    let [array, object, _, document] = inputs(&format!("{{'fields': [{NULL_KEY_ID}]}}"));
    let list = bson_array(PhpArray::list([bson_document(ja(NULL_KEY_ID))]));
    let serializable = bson_document(php_array!["fields" => list]);
    for input in [array, object, serializable, document] {
        let modified = create_data_keys(&input);
        assert_equals(&binary_uuid(), &get(&modified, "fields.0.keyId").unwrap());
    }
}

/// `autoEncryptionEnabled` stands for a client with `autoEncryption`.
#[track_caller]
fn drop_consults_the_server(test: &str, drop: impl Fn(&Database, &str)) {
    let database = own_database(test);
    let Some(fixture) = functional_in(&database, test) else {
        return;
    };
    let options = php_array!["autoEncryptionEnabled" => true];
    let database = Database::new(fixture.manager.clone(), &database, &options).unwrap();
    let create = php_array!["encryptedFields" => php_array!["fields" => PhpArray::new()]];
    database
        .create_encrypted_collection("encrypted", &DataKeys, "local", None, &create)
        .unwrap();
    assert_eq!(3, fixture.collection_names().len());
    drop(&database, "encrypted");
    assert_eq!(0, fixture.collection_names().len());
}

#[test]
fn testDatabaseDropCollectionConsultsEncryptedFieldsFromServer() {
    drop_consults_the_server("DatabaseDropEncrypted", |database, name| {
        database.drop_collection(name, &PhpArray::new()).unwrap();
    });
}

#[test]
fn testCollectionDropConsultsEncryptedFieldsFromServer() {
    drop_consults_the_server("CollectionDropEncrypted", |database, name| {
        let collection = database.get_collection(name, &PhpArray::new()).unwrap();
        collection.drop(&PhpArray::new()).unwrap();
    });
}
