//! `MongoDB\Tests\UnifiedSpecTests\Operation`: runs an operation of a test
//! and checks its result.
//!
//! No test file has the operation `loop`, which upstream has for the Atlas
//! tests, so there is no `Loop`.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Operation.php

use std::cell::RefCell;
#[expect(
    clippy::disallowed_types,
    reason = "a copy of a change stream entity is the same change stream"
)]
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::stream::{
    Resource, StreamError, fopen_with_context, fwrite, rewind, stream_get_contents,
};
use php2rs_compatibility_tools::value::url::hex2bin;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_ext_mongodb::driver::{BulkWriteCommand, Cursor, Session};
use php2rs_mongodb_mongodb::functions::with_transaction;
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::model::{IndexInfo, ResultCursor};
use php2rs_mongodb_mongodb::{ChangeStream, Client, Collection, Database};

use crate::arguments::check_arguments;
use crate::context::Context;
use crate::entity_map::Entity;
use crate::event_observer::set_active_client;
use crate::expected::{check_error, check_expected_error, prepare};
use crate::matches::Matches;
use crate::util::{
    Checked, Stop, boolean, check, fail, has_only_keys, is_instance, list, object, optional,
    prepare_common_options, required, single, string, take, take_document, take_string,
};

const TEST_RUNNER: &str = "testRunner";

/// The class of the exception that carries a [`Stop`] through
/// `with_transaction()`.
const STOPPED: &str = "PHPUnit\\Framework\\Exception";

/// The operations that upstream skips: object, operation, reason.
const UNSUPPORTED: [(&str, &str, &str); 7] = [
    (
        TEST_RUNNER,
        "assertNumberConnectionsCheckedOut",
        "PHP does not implement CMAP",
    ),
    (
        "Client",
        "listDatabaseObjects",
        "listDatabaseObjects is not implemented",
    ),
    (
        "Cursor",
        "iterateOnce",
        "iterateOnce is not implemented (PHPC-1760)",
    ),
    (
        "Database",
        "createCommandCursor",
        "commandCursor API is not yet implemented (PHPLIB-1077)",
    ),
    (
        "Database",
        "listCollectionObjects",
        "listCollectionObjects is not implemented",
    ),
    (
        "Database",
        "runCursorCommand",
        "commandCursor API is not yet implemented (PHPLIB-1077)",
    ),
    (
        "Collection",
        "listIndexNames",
        "listIndexNames is not implemented",
    ),
];

/// An operation of a test.
#[derive(Debug)]
pub struct Operation {
    name: String,
    object: String,
    arguments: PhpArray,
    expect_error: Option<PhpArray>,
    /// The expected result, which can be null.
    expect_result: Option<Value>,
    ignore_result_and_error: bool,
    save_result_as_entity: Option<String>,
}

impl Operation {
    /// `new Operation($o, $context)`.
    pub fn new(o: &Value) -> Checked<Self> {
        let o = object(o)?;
        let expect_error = optional(&o, "expectError", object)?;
        let expect_result = o.get(&Key::from("expectResult")).cloned();
        let save_result_as_entity = optional(&o, "saveResultAsEntity", string)?;
        let has_result = expect_result.is_some() || save_result_as_entity.is_some();
        let ignore = optional(&o, "ignoreResultAndError", boolean)?;
        if ignore.is_some() && (expect_error.is_some() || has_result) {
            return fail(
                "ignoreResultAndError is mutually exclusive with expectError, expectResult, and saveResultAsEntity",
            );
        }
        if let Some(expected) = &expect_error {
            if has_result {
                return fail(
                    "expectError is mutually exclusive with expectResult and saveResultAsEntity",
                );
            }
            check_expected_error(expected)?;
        }
        Ok(Self {
            name: required(&o, "name", string)?,
            object: required(&o, "object", string)?,
            arguments: optional(&o, "arguments", object)?.unwrap_or_default(),
            expect_error,
            expect_result,
            ignore_result_and_error: ignore.unwrap_or(false),
            save_result_as_entity,
        })
    }

    /// `assert(rethrowExceptions: true)`: runs the operation, checks its
    /// outcome and gives its exception.
    fn run_in_callback(&self, context: &Context<'_>) -> Checked<Option<Thrown>> {
        let outcome = match self.execute(context) {
            Ok(outcome) => Ok(outcome),
            Err(Stop::Thrown(thrown)) => Err(thrown),
            Err(stop) => return Err(stop),
        };
        if self.ignore_result_and_error {
            return Ok(outcome.err());
        }
        match (&self.expect_error, outcome) {
            (None, Err(thrown)) => fail(format!(
                "Operation {} threw unexpected {} (code {}): {}",
                self.name,
                thrown.class,
                thrown.code,
                thrown.message.to_string_lossy()
            )),
            (Some(expected), Err(thrown)) => {
                check_error(expected, &thrown, &context.entities)
                    .map_err(|stop| self.named(stop))?;
                Ok(Some(thrown))
            }
            (Some(expected), Ok(outcome)) => fail(format!(
                "Operation {} gave {outcome:?}, not the error {expected:?}",
                self.name
            )),
            (None, Ok(outcome)) => {
                self.check_result(outcome, context)
                    .map_err(|stop| self.named(stop))?;
                Ok(None)
            }
        }
    }

    /// Adds the operation's name to a failure.
    fn named(&self, stop: Stop) -> Stop {
        match stop {
            Stop::Failure(message) => Stop::Failure(format!("Operation {}: {message}", self.name)),
            other => other,
        }
    }

    /// `assert()`.
    pub fn run(&self, context: &Context<'_>) -> Checked {
        self.run_in_callback(context)?;
        // The Rust driver gives a session back to its pool on another
        // thread: the next operation takes it only if that is done.
        thread::sleep(Duration::from_millis(5));
        Ok(())
    }

    /// `ExpectedResult::assert($actual, $saveResultAsEntity)`.
    fn check_result(&self, outcome: Entity, context: &Context<'_>) -> Checked {
        if let Some(expected) = &self.expect_result {
            let Entity::Value(actual) = &outcome else {
                return fail(format!("The result is a {}", outcome.class()));
            };
            Matches::new(expected, Some(&context.entities)).check(actual, "the result matches")?;
        }
        self.save_result_as_entity.as_ref().map_or_else(
            || Ok(()),
            |id| {
                let parent = (self.object != TEST_RUNNER).then_some(self.object.as_str());
                context.entities.set(id, outcome, parent)
            },
        )
    }

    fn execute(&self, context: &Context<'_>) -> Checked<Entity> {
        set_active_client(None);
        if self.object == TEST_RUNNER {
            self.skip_if_not_supported(TEST_RUNNER)?;
            self.execute_for_test_runner(context)?;
            return Ok(Entity::Value(Value::Null));
        }
        let entity = context.entities.get(&self.object)?;
        let class = entity.class();
        self.skip_if_not_supported(&class)?;
        set_active_client(context.entities.root_client_of(&self.object));
        let arguments = self.prepare_arguments(context)?;
        check_arguments(&class, &self.name, &arguments)?;
        match entity {
            Entity::Client(client) => self.execute_for_client(&client, arguments),
            Entity::Database(database) => self.execute_for_database(&database, arguments),
            Entity::Collection(collection) => self.execute_for_collection(&collection, arguments),
            Entity::Session(session) => self.execute_for_session(&session, arguments, context),
            Entity::Bucket(bucket) => self.execute_for_bucket(&bucket, arguments),
            Entity::ChangeStream(stream) => iterate_until_document(&mut *stream.borrow_mut()),
            Entity::Cursor(mut cursor) => {
                if self.name == "close" {
                    drop(cursor);
                    context.entities.close_cursor(&self.object)?;
                    return Ok(Entity::Value(Value::Null));
                }
                iterate_until_document(&mut cursor)
            }
            Entity::Value(_) => fail(format!("Unsupported entity type: {class}")),
        }
    }

    fn skip_if_not_supported(&self, object: &str) -> Checked {
        let found = UNSUPPORTED
            .iter()
            .find(|(class, name, _)| *class == object && *name == self.name);
        match found {
            Some((_, _, reason)) => Err(Stop::Skipped((*reason).to_owned())),
            None => Ok(()),
        }
    }

    /// `prepareArguments()`.
    fn prepare_arguments(&self, context: &Context<'_>) -> Checked<PhpArray> {
        let mut arguments = self.arguments.clone();
        if let Some(client) = arguments.get(&Key::from("client")) {
            context.entities.client(&string(client)?)?;
        }
        if let Some(session) = arguments.get(&Key::from("session")) {
            let session = context.entities.session(&string(session)?)?;
            arguments.insert("session", Value::new_object(session));
        }
        prepare_common_options(arguments)
    }

    /// The failure for an operation that has no code here.
    fn unsupported<T>(&self) -> Checked<T> {
        fail(format!("Unsupported operation: {}", self.name))
    }

    fn execute_for_client(&self, client: &Client, mut options: PhpArray) -> Checked<Entity> {
        let value = match self.name.as_str() {
            "clientBulkWrite" => {
                let models = list(&take(&mut options, "models")?)?;
                let bulk = bulk_write_command(&models, &options)?;
                prepare(&client.bulk_write(&bulk, &options)?)?
            }
            "createChangeStream" => {
                let pipeline = take_pipeline(&mut options)?;
                return Ok(change_stream(client.watch(&pipeline, &options)?));
            }
            "dropDatabase" => {
                let database = take_string(&mut options, "database")?;
                client.drop_database(&database, &options)?;
                Value::Null
            }
            "listDatabaseNames" => values(client.list_database_names(&options)?),
            "listDatabases" => {
                let databases = client.list_databases(&options)?;
                values(databases.iter().map(|info| Value::Array(info.debug_info())))
            }
            _ => return self.unsupported(),
        };
        Ok(Entity::Value(value))
    }

    fn execute_for_database(&self, database: &Database, mut options: PhpArray) -> Checked<Entity> {
        let value = match self.name.as_str() {
            "aggregate" => {
                let pipeline = take_pipeline(&mut options)?;
                documents(&database.aggregate(&pipeline, &options)?)?
            }
            "createChangeStream" => {
                let pipeline = take_pipeline(&mut options)?;
                return Ok(change_stream(database.watch(&pipeline, &options)?));
            }
            "createCollection" => {
                let name = take_string(&mut options, "collection")?;
                database.create_collection(&name, &options)?;
                Value::Null
            }
            "dropCollection" => {
                let name = take_string(&mut options, "collection")?;
                database.drop_collection(&name, &options)?;
                Value::Null
            }
            "listCollectionNames" => {
                let names = database.list_collection_names(&options)?;
                values(names.iter().map(|name| Value::from(name.as_str())))
            }
            "listCollections" => {
                let collections = database.list_collections(&options)?;
                values(
                    collections
                        .iter()
                        .map(|info| Value::Array(info.debug_info())),
                )
            }
            "modifyCollection" => {
                let name = take_string(&mut options, "collection")?;
                let mut command_options = PhpArray::new();
                for name in ["session", "writeConcern"] {
                    if let Some(value) = options.remove(&Key::from(name)) {
                        command_options.insert(name, value);
                    }
                }
                database.modify_collection(&name, &options, &command_options)?
            }
            "runCommand" => {
                let command = take_document(&mut options, "command")?;
                options.remove(&Key::from("commandName"));
                let cursor = database.command(&command, &options)?;
                cursor.to_array()?.first().cloned().unwrap_or_default()
            }
            _ => return self.unsupported(),
        };
        Ok(Entity::Value(value))
    }

    fn execute_for_collection(
        &self,
        collection: &Collection,
        mut options: PhpArray,
    ) -> Checked<Entity> {
        let value = match self.name.as_str() {
            "aggregate" => {
                let pipeline = take_pipeline(&mut options)?;
                documents(&collection.aggregate(&pipeline, &options)?)?
            }
            "createChangeStream" => {
                let pipeline = take_pipeline(&mut options)?;
                return Ok(change_stream(collection.watch(&pipeline, &options)?));
            }
            "createFindCursor" => {
                let filter = take_document(&mut options, "filter")?;
                let cursor = collection.find(&filter, &options)?;
                return Ok(Entity::Cursor(cursor.inner().clone()));
            }
            "count"
            | "countDocuments"
            | "distinct"
            | "estimatedDocumentCount"
            | "find"
            | "findOne" => self.read(collection, options)?,
            "bulkWrite" | "deleteMany" | "deleteOne" | "insertMany" | "insertOne"
            | "replaceOne" | "updateMany" | "updateOne" => self.write(collection, options)?,
            "findOneAndDelete" | "findOneAndReplace" | "findOneAndUpdate" => {
                self.find_and_modify(collection, options)?
            }
            "mapReduce" => {
                return Err(Stop::Skipped(
                    "mapReduce operation is not supported".to_owned(),
                ));
            }
            "drop" => {
                collection.drop(&options)?;
                Value::Null
            }
            "rename" => {
                let name = take_string(&mut options, "to")?;
                collection.rename(&name, None, &options)?;
                Value::Null
            }
            _ => self.manage_indexes(collection, options)?,
        };
        Ok(Entity::Value(value))
    }

    fn read(&self, collection: &Collection, mut options: PhpArray) -> Checked<Value> {
        if self.name == "estimatedDocumentCount" {
            return Ok(Value::Int(collection.estimated_document_count(&options)?));
        }
        let filter = take_document(&mut options, "filter")?;
        Ok(match self.name.as_str() {
            "count" => Value::Int(collection.count(&filter, &options)?),
            "countDocuments" => Value::Int(collection.count_documents(&filter, &options)?),
            "distinct" => {
                let name = take_string(&mut options, "fieldName")?;
                Value::Array(collection.distinct(&name, &filter, &options)?)
            }
            "find" => documents(&collection.find(&filter, &options)?)?,
            _ => collection.find_one(&filter, &options)?,
        })
    }

    fn write(&self, collection: &Collection, mut options: PhpArray) -> Checked<Value> {
        match self.name.as_str() {
            "bulkWrite" => {
                let requests = list(&take(&mut options, "requests")?)?;
                let requests: Vec<Value> = requests
                    .iter()
                    .map(bulk_write_request)
                    .collect::<Checked<_>>()?;
                let requests = PhpArray::list(requests);
                return Ok(prepare(&collection.bulk_write(&requests, &options)?)?);
            }
            "insertMany" => {
                let documents = list(&take(&mut options, "documents")?)?;
                let documents = PhpArray::list(documents);
                return Ok(prepare(&collection.insert_many(&documents, &options)?)?);
            }
            "insertOne" => {
                let document = take_document(&mut options, "document")?;
                return Ok(prepare(&collection.insert_one(&document, &options)?)?);
            }
            _ => {}
        }
        let filter = take_document(&mut options, "filter")?;
        let result = match self.name.as_str() {
            "deleteMany" => prepare(&collection.delete_many(&filter, &options)?),
            "deleteOne" => prepare(&collection.delete_one(&filter, &options)?),
            "replaceOne" => {
                let replacement = take_document(&mut options, "replacement")?;
                prepare(&collection.replace_one(&filter, &replacement, &options)?)
            }
            "updateMany" => {
                let update = take_update(&mut options)?;
                prepare(&collection.update_many(&filter, &update, &options)?)
            }
            _ => {
                let update = take_update(&mut options)?;
                prepare(&collection.update_one(&filter, &update, &options)?)
            }
        };
        Ok(result?)
    }

    fn find_and_modify(&self, collection: &Collection, mut options: PhpArray) -> Checked<Value> {
        if let Some(value) = optional(&options, "returnDocument", string)? {
            // The constants of `FindOneAndReplace` and `FindOneAndUpdate`.
            let value = match value.to_lowercase().as_str() {
                "before" => 1,
                "after" => 2,
                other => return fail(format!("returnDocument is {other}")),
            };
            options.insert("returnDocument", Value::Int(value));
        }
        let filter = take_document(&mut options, "filter")?;
        Ok(match self.name.as_str() {
            "findOneAndDelete" => collection.find_one_and_delete(&filter, &options)?,
            "findOneAndReplace" => {
                let replacement = take_document(&mut options, "replacement")?;
                collection.find_one_and_replace(&filter, &replacement, &options)?
            }
            _ => {
                let update = take_update(&mut options)?;
                collection.find_one_and_update(&filter, &update, &options)?
            }
        })
    }

    fn manage_indexes(&self, collection: &Collection, mut options: PhpArray) -> Checked<Value> {
        let none = PhpArray::new();
        Ok(match self.name.as_str() {
            "createIndex" => {
                let keys = take_document(&mut options, "keys")?;
                Value::from(collection.create_index(&keys, &options)?.as_str())
            }
            "dropIndex" => {
                let name = take_string(&mut options, "name")?;
                collection.drop_index(&name, &options)?;
                Value::Null
            }
            "dropIndexes" => {
                collection.drop_indexes(&options)?;
                Value::Null
            }
            "listIndexes" => {
                let indexes = collection.list_indexes(&options)?;
                values(indexes.iter().map(|info| Value::Array(info.debug_info())))
            }
            "createSearchIndex" => {
                let mut model = object(&take(&mut options, "model")?)?;
                let definition = take_document(&mut model, "definition")?;
                let name = collection.create_search_index(&definition, &model)?;
                Value::from(name.as_str())
            }
            "createSearchIndexes" => {
                let models = list(&take(&mut options, "models")?)?;
                let models: Vec<Value> = models
                    .iter()
                    .map(|model| object(model).map(Value::Array))
                    .collect::<Checked<_>>()?;
                let names = collection.create_search_indexes(&PhpArray::list(models), &none)?;
                values(names.iter().map(|name| Value::from(name.as_str())))
            }
            "dropSearchIndex" => {
                let name = take_string(&mut options, "name")?;
                collection.drop_search_index(&name, &none)?;
                Value::Null
            }
            "updateSearchIndex" => {
                let name = take_string(&mut options, "name")?;
                let definition = take_document(&mut options, "definition")?;
                collection.update_search_index(&name, &definition, &none)?;
                Value::Null
            }
            "listSearchIndexes" => {
                if let Some(more) = options.remove(&Key::from("aggregationOptions")) {
                    for (name, value) in &object(&more)? {
                        options.insert(name.clone(), value.clone());
                    }
                }
                values(collection.list_search_indexes(&options)?.values()?)
            }
            _ => return self.unsupported(),
        })
    }

    fn execute_for_session(
        &self,
        session: &Session,
        mut options: PhpArray,
        context: &Context<'_>,
    ) -> Checked<Entity> {
        match self.name.as_str() {
            "abortTransaction" => session.abort_transaction()?,
            "commitTransaction" => session.commit_transaction()?,
            "endSession" => session.end_session(),
            "startTransaction" => session.start_transaction(&options)?,
            "withTransaction" => {
                let operations = operations(&take(&mut options, "callback")?)?;
                let mut stopped = None;
                let callback = |_: &Session| {
                    for operation in &operations {
                        match operation.run_in_callback(context) {
                            Ok(None) => {}
                            Ok(Some(thrown)) => return Err(thrown),
                            Err(stop) => {
                                stopped = Some(stop);
                                return Err(Thrown::new(STOPPED, "", 0));
                            }
                        }
                    }
                    Ok(())
                };
                let result = with_transaction(session, callback, &options);
                if let Some(stop) = stopped {
                    return Err(stop);
                }
                result?;
            }
            _ => return self.unsupported(),
        }
        Ok(Entity::Value(Value::Null))
    }

    fn execute_for_bucket(&self, bucket: &Bucket, mut options: PhpArray) -> Checked<Entity> {
        let value = match self.name.as_str() {
            "delete" => {
                bucket.delete(&take(&mut options, "id")?)?;
                Value::Null
            }
            "deleteByName" => {
                bucket.delete_by_name(&take_string(&mut options, "filename")?)?;
                Value::Null
            }
            "download" => contents(&bucket.open_download_stream(&take(&mut options, "id")?)?)?,
            "downloadByName" => {
                let name = take_string(&mut options, "filename")?;
                contents(&bucket.open_download_stream_by_name(&name, &options)?)?
            }
            "rename" => {
                let id = take(&mut options, "id")?;
                bucket.rename(&id, &take_string(&mut options, "newFilename")?)?;
                Value::Null
            }
            "renameByName" => {
                let name = take_string(&mut options, "filename")?;
                bucket.rename_by_name(&name, &take_string(&mut options, "newFilename")?)?;
                Value::Null
            }
            "upload" | "uploadWithId" => {
                if self.name == "uploadWithId" {
                    let id = take(&mut options, "id")?;
                    options.insert("_id", id);
                }
                let source = source_stream(&take(&mut options, "source")?)?;
                let name = take_string(&mut options, "filename")?;
                bucket.upload_from_stream(&name, &source, &options)?
            }
            _ => return self.unsupported(),
        };
        Ok(Entity::Value(value))
    }

    /// The client's name in the arguments: `prepareArguments()` replaces it.
    fn client(&self) -> Checked<String> {
        required(&self.arguments, "client", string)
    }

    fn execute_for_test_runner(&self, context: &Context<'_>) -> Checked {
        let mut arguments = self.prepare_arguments(context)?;
        check_arguments(TEST_RUNNER, &self.name, &arguments)?;
        match self.name.as_str() {
            "assertCollectionExists" | "assertCollectionNotExists" => {
                let database = take_string(&mut arguments, "databaseName")?;
                let name = take_string(&mut arguments, "collectionName")?;
                let names = context
                    .internal_client
                    .select_database(&database, &PhpArray::new())?
                    .list_collection_names(&PhpArray::new())?;
                self.check_exists(&name, &names)
            }
            "assertIndexExists" | "assertIndexNotExists" => {
                let database = take_string(&mut arguments, "databaseName")?;
                let collection = take_string(&mut arguments, "collectionName")?;
                let name = take_string(&mut arguments, "indexName")?;
                let indexes = context
                    .internal_client
                    .select_collection(&database, &collection, &PhpArray::new())?
                    .list_indexes(&PhpArray::new())?;
                let names: Vec<String> = indexes.iter().map(IndexInfo::name).collect();
                self.check_exists(&name, &names)
            }
            "assertSameLsidOnLastTwoCommands" | "assertDifferentLsidOnLastTwoCommands" => {
                let observer = context.event_observer(&self.client()?)?;
                let [last, previous] = observer.lsids_on_last_two_commands()?;
                let must_be_same = self.name == "assertSameLsidOnLastTwoCommands";
                check(loose_equals(&last, &previous) == must_be_same, || {
                    format!("{}: {last:?}, {previous:?}", self.name)
                })
            }
            "createEntities" => {
                context.create_entities(&list(&take(&mut arguments, "entities")?)?)?;
                context.start_event_observers();
                Ok(())
            }
            "failPoint" => {
                let client = context.entities.client(&self.client()?)?;
                let fail_point = take_document(&mut arguments, "failPoint")?;
                context.configure_fail_point(&fail_point, client.manager())
            }
            _ => self.check_session(context),
        }
    }

    /// The assertions on a session. A session of a replica set is never
    /// pinned to a server.
    fn check_session(&self, context: &Context<'_>) -> Checked {
        let id = required(&self.arguments, "session", string)?;
        let session = context.entities.session(&id)?;
        match self.name.as_str() {
            "assertSessionTransactionState" => {
                let expected = required(&self.arguments, "state", string)?;
                let actual = session.transaction_state();
                check(expected == actual, || {
                    format!("The transaction state is {actual}, not {expected}")
                })
            }
            "assertSessionDirty" => {
                check(session.is_dirty(), || "The session is not dirty".to_owned())
            }
            "assertSessionNotDirty" => {
                check(!session.is_dirty(), || "The session is dirty".to_owned())
            }
            "assertSessionUnpinned" => Ok(()),
            "assertSessionPinned" | "targetedFailPoint" => fail("Session is pinned"),
            _ => self.unsupported(),
        }
    }

    fn check_exists(&self, name: &str, names: &[String]) -> Checked {
        let must_exist = !self.name.contains("NotExists");
        check(
            names.iter().any(|known| known == name) == must_exist,
            || format!("{}: {name}, {names:?}", self.name),
        )
    }
}

/// The operations of a list.
pub fn operations(value: &Value) -> Checked<Vec<Operation>> {
    list(value)?.iter().map(Operation::new).collect()
}

fn values(values: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(PhpArray::list(values))
}

fn documents(cursor: &ResultCursor) -> Checked<Value> {
    Ok(values(cursor.to_array()?))
}

#[expect(
    clippy::disallowed_types,
    reason = "a copy of a change stream entity is the same change stream"
)]
fn change_stream(stream: ChangeStream) -> Entity {
    Entity::ChangeStream(Rc::new(RefCell::new(stream)))
}

fn take_pipeline(arguments: &mut PhpArray) -> Checked<Value> {
    let pipeline = take(arguments, "pipeline")?;
    list(&pipeline).map(|_| pipeline)
}

/// An update: a document or a pipeline.
fn take_update(arguments: &mut PhpArray) -> Checked<Value> {
    let update = take(arguments, "update")?;
    let is_update = matches!(update, Value::Array(_)) || is_instance(&update, "stdClass");
    check(is_update, || format!("The update is {update:?}"))?;
    Ok(update)
}

/// `prepareBulkWriteRequest($request)`.
fn bulk_write_request(request: &Value) -> Checked<Value> {
    let (kind, options) = single(&object(request)?)?;
    let mut options = object(&options)?;
    let arguments = match kind.as_str() {
        "insertOne" => vec![take_document(&mut options, "document")?],
        "deleteMany" | "deleteOne" => {
            vec![
                take_document(&mut options, "filter")?,
                Value::Array(options),
            ]
        }
        "replaceOne" | "updateMany" | "updateOne" => {
            let filter = take_document(&mut options, "filter")?;
            let update = if kind == "replaceOne" {
                take_document(&mut options, "replacement")?
            } else {
                take_update(&mut options)?
            };
            vec![filter, update, Value::Array(options)]
        }
        _ => return fail(format!("Unsupported bulk write request: {kind}")),
    };
    Ok(Value::Array(php_array![kind.as_str() => values(arguments)]))
}

/// `prepareBulkWriteCommand($models, $options)`.
fn bulk_write_command(models: &[Value], options: &PhpArray) -> Checked<BulkWriteCommand> {
    let bulk = BulkWriteCommand::new(options)?;
    for model in models {
        let (kind, options) = single(&object(model)?)?;
        let mut options = object(&options)?;
        let namespace = take_string(&mut options, "namespace")?;
        if kind == "insertOne" {
            bulk.insert_one(&namespace, &take_document(&mut options, "document")?)?;
            continue;
        }
        let filter = take_document(&mut options, "filter")?;
        match kind.as_str() {
            "deleteMany" => bulk.delete_many(&namespace, &filter, &options)?,
            "deleteOne" => bulk.delete_one(&namespace, &filter, &options)?,
            "replaceOne" => {
                let replacement = take_document(&mut options, "replacement")?;
                bulk.replace_one(&namespace, &filter, &replacement, &options)?;
            }
            "updateMany" => {
                let update = take_update(&mut options)?;
                bulk.update_many(&namespace, &filter, &update, &options)?;
            }
            "updateOne" => {
                let update = take_update(&mut options)?;
                bulk.update_one(&namespace, &filter, &update, &options)?;
            }
            _ => return fail(format!("Unsupported bulk write model: {kind}")),
        }
    }
    Ok(bulk)
}

/// The exception of a stream error: the tests have no warnings.
fn stream_error<T>(result: Result<T, StreamError>) -> Checked<T> {
    match result {
        Ok(value) => Ok(value),
        Err(StreamError::Thrown(thrown)) => Err(thrown.into()),
        Err(error) => fail(format!("{error:?}")),
    }
}

/// `stream_get_contents($stream)`.
fn contents(stream: &Resource) -> Checked<Value> {
    let contents = stream_get_contents(stream, None, -1)?;
    Ok(contents.map_or(Value::Bool(false), Value::String))
}

/// The stream of `{$$hexBytes: ...}` (`prepareUploadArguments()`).
fn source_stream(source: &Value) -> Checked<Value> {
    let source = object(source)?;
    has_only_keys(&source, &["$$hexBytes"])?;
    let hex = required(&source, "$$hexBytes", string)?;
    let Some(bytes) = hex2bin(hex.as_bytes()) else {
        return fail(format!("$$hexBytes is {hex}"));
    };
    let Some(stream) = stream_error(fopen_with_context(b"php://temp", b"w+b", None))? else {
        return fail("php://temp cannot be opened");
    };
    fwrite(&stream, &bytes)?;
    rewind(&stream)?;
    Ok(Value::Resource(stream))
}

/// A cursor or a change stream.
trait Iterated {
    fn rewind(&mut self) -> Result<(), Thrown>;
    fn next(&mut self) -> Result<(), Thrown>;
    /// The current document of a valid iterator.
    fn document(&self) -> Result<Option<Value>, Thrown>;
    fn is_new(&self) -> bool;
}

impl Iterated for Cursor {
    fn rewind(&mut self) -> Result<(), Thrown> {
        Self::rewind(self)
    }

    fn next(&mut self) -> Result<(), Thrown> {
        Self::next(self)
    }

    fn document(&self) -> Result<Option<Value>, Thrown> {
        if self.valid() {
            Ok(self.current())
        } else {
            Ok(None)
        }
    }

    fn is_new(&self) -> bool {
        self.key().is_none()
    }
}

impl Iterated for ChangeStream {
    fn rewind(&mut self) -> Result<(), Thrown> {
        Self::rewind(self)
    }

    fn next(&mut self) -> Result<(), Thrown> {
        Self::next(self)
    }

    fn document(&self) -> Result<Option<Value>, Thrown> {
        if self.valid() {
            self.current()
        } else {
            Ok(None)
        }
    }

    fn is_new(&self) -> bool {
        self.key().is_none()
    }
}

/// `iterateUntilDocumentOrError($cursorOrChangeStream)`. The first step is
/// a rewind: the first batch can have a document.
fn iterate_until_document(iterator: &mut impl Iterated) -> Checked<Entity> {
    let start = Instant::now();
    if iterator.is_new() {
        iterator.rewind()?;
    } else {
        iterator.next()?;
    }
    loop {
        if let Some(document) = iterator.document()? {
            return Ok(Entity::Value(document));
        }
        if start.elapsed() > Duration::from_secs(10) {
            return fail("iterateUntilDocumentOrError timed out");
        }
        iterator.next()?;
    }
}
