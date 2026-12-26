//! `MongoDB\Tests\UnifiedSpecTests\UnifiedTestRunner`: runs the tests of
//! the JSON files, on one server or on a replica set. The steps that
//! upstream has for sharded clusters and Atlas are not here.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/UnifiedTestRunner.php tests/UnifiedSpecTests/UnifiedTestCase.php tests/UnifiedSpecTests/CollectionData.php

use std::fs;
use std::path::Path;

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_ext_mongodb::bson::{Document, TypeMap};
use php2rs_ext_mongodb::driver::{Command, ReadConcern, ReadPreference, WriteConcern};
use php2rs_ext_mongodb::exception;
use php2rs_mongodb_mongodb::Client;

use crate::context::Context;
use crate::entity_map::EntityMap;
use crate::event_observer::set_active_client;
use crate::matches::{ExtraRootKeys, Matches, Operators};
use crate::operation::Operation;
use crate::requirements::{TestServer, version};
use crate::util::{Checked, Stop, check, fail, field, list, object, optional, required, string};

const MIN_SCHEMA_VERSION: &str = "1.0";
const MAX_SCHEMA_VERSION: &str = "1.21";

/// The server's errors that `killAllSessions` can give: `Interrupted`
/// (SERVER-38335) and `Unauthorized` (SERVER-54216).
const IGNORED_ERRORS: [i64; 2] = [11601, 13];

/// A test of a file (`UnifiedTestCase`).
#[derive(Debug)]
pub struct TestCase {
    /// The descriptions of the file and of the test.
    pub name: String,
    test: PhpArray,
    /// The fields of the file.
    file: PhpArray,
}

impl TestCase {
    /// `UnifiedTestCase::fromFile($filename)`.
    pub fn from_file(path: &Path) -> Checked<Vec<Self>> {
        let json = fs::read(path).or_else(|error| fail(format!("{}: {error}", path.display())))?;
        let file = object(&Document::from_json(&json)?.to_php(&TypeMap::default())?)?;
        let description = required(&file, "description", string)?;
        required(&file, "tests", list)?
            .iter()
            .map(|test| {
                let test = object(test)?;
                let name = required(&test, "description", string)?;
                Ok(Self {
                    name: format!("{description}: {name}"),
                    test,
                    file: file.clone(),
                })
            })
            .collect()
    }
}

/// The runner of the tests.
pub struct TestRunner<'a> {
    uri: &'a str,
    internal_client: Client,
    server: TestServer,
    /// Gets the entities after each test.
    pub entity_map_observer: Option<&'a dyn Fn(&EntityMap)>,
}

impl<'a> TestRunner<'a> {
    /// `new UnifiedTestRunner($internalClientUri)`.
    pub fn new(uri: &'a str) -> Checked<Self> {
        let internal_client = Client::new(Some(uri), &PhpArray::new(), &PhpArray::new())?;
        Ok(Self {
            uri,
            server: TestServer::new(&internal_client)?,
            internal_client,
            entity_map_observer: None,
        })
    }

    /// `run($test)`.
    pub fn run(&self, test: &TestCase) -> Checked {
        set_active_client(None);
        self.kill_all_sessions()?;
        let result = self.run_test(test);
        if matches!(result, Err(Stop::Failure(_) | Stop::Thrown(_))) {
            self.kill_all_sessions()?;
        }
        result
    }

    fn run_test(&self, TestCase { test, file, .. }: &TestCase) -> Checked {
        let schema_version = required(file, "schemaVersion", string)?;
        let number = version(&schema_version)?;
        if number < version(MIN_SCHEMA_VERSION)? || number > version(MAX_SCHEMA_VERSION)? {
            return Err(Stop::Incomplete(format!(
                "Test format schema version \"{schema_version}\" is not supported"
            )));
        }
        if let Some(requirements) = field(file, "runOnRequirements") {
            self.server.check(&requirements)?;
        }
        if let Some(reason) = optional(test, "skipReason", string)? {
            return Err(Stop::Skipped(reason));
        }
        if let Some(requirements) = field(test, "runOnRequirements") {
            self.server.check(&requirements)?;
        }
        let operations = required(test, "operations", list)?;
        for data in optional(file, "initialData", list)?.unwrap_or_default() {
            CollectionData::new(&data)?.prepare(&self.internal_client)?;
        }
        let context = Context::new(&self.internal_client, self.uri);
        let result = run_operations(&context, file, &operations);
        if let Some(observer) = self.entity_map_observer {
            observer(&context.entities);
        }
        result?;
        if let Some(events) = optional(test, "expectEvents", list)? {
            context.check_events(&events)?;
        }
        if let Some(outcome) = optional(test, "outcome", list)? {
            check(!outcome.is_empty(), || "outcome is empty".to_owned())?;
            for data in &outcome {
                CollectionData::new(data)?.check_outcome(&self.internal_client)?;
            }
        }
        Ok(())
    }

    /// `killAllSessions()`: ends the transactions that a failed test left.
    fn kill_all_sessions(&self) -> Checked {
        let kill = php_array!["killAllSessions" => PhpArray::new()];
        let killed = self.internal_client.manager().execute_command(
            "admin",
            &Command::new(&Value::Array(kill), &PhpArray::new())?,
            &PhpArray::new(),
        );
        match killed {
            Err(thrown)
                if !exception::is_a(&thrown.class, exception::SERVER_EXCEPTION)
                    || !IGNORED_ERRORS.contains(&thrown.code) =>
            {
                Err(thrown.into())
            }
            _ => Ok(()),
        }
    }
}

/// Makes the entities and runs the operations, with the observers of the
/// events.
fn run_operations(context: &Context<'_>, file: &PhpArray, operations: &[Value]) -> Checked {
    if let Some(entities) = optional(file, "createEntities", list)? {
        context.create_entities(&entities)?;
    }
    context.start_event_observers();
    let result = operations
        .iter()
        .try_for_each(|operation| Operation::new(operation)?.run(context));
    context.stop_event_observers();
    set_active_client(None);
    context.disable_fail_points()?;
    result
}

/// The documents of a collection, before or after a test.
struct CollectionData {
    collection: String,
    database: String,
    documents: Vec<Value>,
    create_options: PhpArray,
}

impl CollectionData {
    fn new(o: &Value) -> Checked<Self> {
        let o = object(o)?;
        let documents = required(&o, "documents", list)?;
        for document in &documents {
            object(document)?;
        }
        let create_options = optional(&o, "createOptions", object)?.unwrap_or_default();
        for name in ["writeConcern", "session"] {
            check(field(&create_options, name).is_none(), || {
                format!("createOptions has {name}")
            })?;
        }
        Ok(Self {
            collection: required(&o, "collectionName", string)?,
            database: required(&o, "databaseName", string)?,
            documents,
            create_options,
        })
    }

    /// `prepareInitialData($client)`.
    fn prepare(&self, client: &Client) -> Checked {
        let majority = WriteConcern::new(&Value::from("majority"), None, None)?.object();
        let none = PhpArray::new();
        let database =
            client.select_database(&self.database, &php_array!["writeConcern" => majority])?;
        database.drop_collection(&self.collection, &none)?;
        if self.documents.is_empty() || !self.create_options.is_empty() {
            database.create_collection(&self.collection, &self.create_options)?;
        }
        if !self.documents.is_empty() {
            database
                .select_collection(&self.collection, &none)?
                .insert_many(&PhpArray::list(self.documents.iter().cloned()), &none)?;
        }
        Ok(())
    }

    /// `assertOutcome($client)`.
    fn check_outcome(&self, client: &Client) -> Checked {
        let options = php_array![
            "readConcern" => ReadConcern::new(Some(ReadConcern::LOCAL)).object(),
            "readPreference" => ReadPreference::default().object(),
        ];
        let sort = php_array!["sort" => php_array!["_id" => 1]];
        let documents = client
            .select_collection(&self.database, &self.collection, &options)?
            .find(&Value::Array(PhpArray::new()), &sort)?
            .to_array()?;
        check(documents.len() == self.documents.len(), || {
            format!(
                "{}: {} documents expected, not {documents:?}",
                self.collection,
                self.documents.len()
            )
        })?;
        for (index, (expected, actual)) in self.documents.iter().zip(&documents).enumerate() {
            Matches::with_options(expected, None, ExtraRootKeys::Refused, Operators::Compared)
                .check(actual, &format!("documents[{index}] match"))?;
        }
        Ok(())
    }
}
