//! `MongoDB\Operation\CreateEncryptedCollection` and
//! `DropEncryptedCollection`: a collection for Queryable Encryption, with
//! its metadata collections.
//!
//! Upstream: mongodb/mongodb src/Operation/CreateEncryptedCollection.php src/Operation/DropEncryptedCollection.php

use php2rs_compatibility_tools::value::object::is_instance;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::{PackedArray, SERIALIZABLE, TypeMap, TypeMapEntry};
use php2rs_ext_mongodb::driver::{ClientEncryption, Manager};

use super::{CreateCollection, CreateIndexes, DropCollection};
use crate::exception;
use crate::functions::{document_to_array, is_document, option, server_supports_feature};

/// The first wire version with Queryable Encryption version 2.
const WIRE_VERSION_FOR_QUERYABLE_ENCRYPTION_V2: i64 = 21;

/// The checked `encryptedFields` option, as an array.
fn encrypted_fields(options: &PhpArray) -> Result<PhpArray, Thrown> {
    let fields = option(options, "encryptedFields")
        .ok_or_else(|| exception::invalid_argument("\"encryptedFields\" option is required"))?;
    if !is_document(fields) {
        return Err(exception::expected_document_type(
            "\"encryptedFields\" option",
            fields,
        ));
    }
    document_to_array(fields)
}

/// The names of the metadata collections.
fn metadata_collections(
    collection_name: &str,
    encrypted_fields: &PhpArray,
) -> Result<[String; 2], Thrown> {
    let name = |key: &str, suffix: &str| {
        option(encrypted_fields, key).map_or_else(
            || Ok(format!("enxcol_.{collection_name}.{suffix}")),
            |name| Ok(ops::to_string(name)?.to_string_lossy().into_owned()),
        )
    };
    Ok([
        name("escCollection", "esc")?,
        name("ecocCollection", "ecoc")?,
    ])
}

/// `MongoDB\Operation\CreateEncryptedCollection`.
#[derive(Debug, Clone)]
pub struct CreateEncryptedCollection {
    database_name: String,
    collection_name: String,
    options: PhpArray,
    create_collection: CreateCollection,
    create_metadata_collections: Vec<CreateCollection>,
    create_safe_content_index: CreateIndexes,
}

impl CreateEncryptedCollection {
    /// `new CreateEncryptedCollection($databaseName, $collectionName,
    /// $options)`: the options of `CreateCollection`; `encryptedFields` is
    /// required.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let fields = encrypted_fields(options)?;
        let create_collection = CreateCollection::new(database_name, collection_name, options)?;
        let key = PhpArray::from_iter([("_id", Value::Int(1))]);
        let clustered_index =
            PhpArray::from_iter([("key", Value::Array(key)), ("unique", Value::Bool(true))]);
        let metadata_options =
            PhpArray::from_iter([("clusteredIndex", Value::Array(clustered_index))]);
        let create_metadata_collections = metadata_collections(collection_name, &fields)?
            .iter()
            .map(|name| CreateCollection::new(database_name, name, &metadata_options))
            .collect::<Result<_, _>>()?;
        let safe_content = PhpArray::from_iter([("__safeContent__", Value::Int(1))]);
        let index = PhpArray::from_iter([("key", Value::Array(safe_content))]);
        Ok(Self {
            database_name: database_name.to_owned(),
            collection_name: collection_name.to_owned(),
            options: options.clone(),
            create_collection,
            create_metadata_collections,
            create_safe_content_index: CreateIndexes::new(
                database_name,
                collection_name,
                &PhpArray::list([Value::Array(index)]),
                &PhpArray::new(),
            )?,
        })
    }

    /// `createDataKeys($clientEncryption, $kmsProvider, $masterKey)`: a
    /// data key for each field whose `keyId` is `null`. Returns the new
    /// `encryptedFields`.
    pub fn create_data_keys(
        &mut self,
        client_encryption: &dyn ClientEncryption,
        kms_provider: &str,
        master_key: Option<&PhpArray>,
    ) -> Result<PhpArray, Thrown> {
        let mut encrypted_fields = encrypted_fields(&self.options)?;
        let Some(fields) = option(&encrypted_fields, "fields").cloned() else {
            return Ok(encrypted_fields);
        };
        let fields = match &fields {
            Value::Object(object) => {
                if let Some(list) = object.downcast_ref::<PackedArray>() {
                    list.to_php(&TypeMap {
                        root: Some(TypeMapEntry::Array),
                        document: Some(TypeMapEntry::Object),
                        array: Some(TypeMapEntry::Array),
                        ..TypeMap::default()
                    })?
                } else if is_instance(&**object, SERIALIZABLE)
                    && let Some(serialized) = object.call_method("bsonSerialize", &[])
                {
                    serialized?
                } else {
                    fields
                }
            }
            _ => fields,
        };
        encrypted_fields.insert("fields", fields.clone());
        // The server gives the error for a wrong type.
        let Value::Array(mut fields) = fields else {
            return Ok(encrypted_fields);
        };
        let options = master_key.map_or_else(PhpArray::new, |key| {
            PhpArray::from_iter([("masterKey", Value::Array(key.clone()))])
        });
        for (key, field) in &fields.clone() {
            if !matches!(field, Value::Array(_) | Value::Object(_)) {
                continue;
            }
            let mut field = document_to_array(field)?;
            if matches!(field.get(&Key::from("keyId")), Some(Value::Null)) {
                field.insert(
                    "keyId",
                    client_encryption.create_data_key(kms_provider, &options)?,
                );
                fields.insert(key.clone(), Value::Array(field));
            }
        }
        encrypted_fields.insert("fields", Value::Array(fields));
        self.options
            .insert("encryptedFields", Value::Array(encrypted_fields.clone()));
        self.create_collection =
            CreateCollection::new(&self.database_name, &self.collection_name, &self.options)?;
        Ok(encrypted_fields)
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        let server = manager.select_server(None)?;
        if !server_supports_feature(&server, WIRE_VERSION_FOR_QUERYABLE_ENCRYPTION_V2)? {
            return Err(Thrown::new(
                exception::UNSUPPORTED_EXCEPTION,
                "Driver support of Queryable Encryption is incompatible with server. Upgrade server to use Queryable Encryption.",
                0,
            ));
        }
        for create in &self.create_metadata_collections {
            create.execute(manager)?;
        }
        self.create_collection.execute(manager)?;
        self.create_safe_content_index.execute(manager).map(|_| ())
    }
}

/// `MongoDB\Operation\DropEncryptedCollection`.
#[derive(Debug, Clone)]
pub struct DropEncryptedCollection {
    drop_collection: DropCollection,
    drop_metadata_collections: Vec<DropCollection>,
}

impl DropEncryptedCollection {
    /// `new DropEncryptedCollection($databaseName, $collectionName,
    /// $options)`: `encryptedFields` is required.
    pub fn new(
        database_name: &str,
        collection_name: &str,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let fields = encrypted_fields(options)?;
        let drop_metadata_collections = metadata_collections(collection_name, &fields)?
            .iter()
            .map(|name| DropCollection::new(database_name, name, &PhpArray::new()))
            .collect::<Result<_, _>>()?;
        let mut options = options.clone();
        options.remove(&Key::from("encryptedFields"));
        Ok(Self {
            drop_collection: DropCollection::new(database_name, collection_name, &options)?,
            drop_metadata_collections,
        })
    }

    /// `execute($server)`.
    pub fn execute(&self, manager: &Manager) -> Result<(), Thrown> {
        for drop in &self.drop_metadata_collections {
            drop.execute(manager)?;
        }
        self.drop_collection.execute(manager)
    }
}
