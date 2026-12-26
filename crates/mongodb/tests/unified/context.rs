//! `MongoDB\Tests\UnifiedSpecTests\Context`: the entities, the event
//! observers and the fail points of a test.
//!
//! No test file has `storeEventsAsEntities`, which upstream has for the
//! Atlas tests, so there is no `EventCollector`.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Context.php tests/UnifiedSpecTests/ManagesFailPointsTrait.php

use std::cell::RefCell;
use std::collections::HashMap;
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
use std::sync::Arc;

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_ext_mongodb::driver::monitoring::{add_subscriber, remove_subscriber};
use php2rs_ext_mongodb::driver::{Command, Manager, ServerApi};
use php2rs_ext_mongodb::exception;
use php2rs_mongodb_mongodb::Client;

use crate::entity_map::{Entity, EntityMap};
use crate::event_observer::EventObserver;
use crate::util::{
    Checked, Stop, boolean, check, fail, field, has_only_keys, integer, list, object, optional,
    prepare_common_options, required, single, string, strings,
};

/// The context of a test.
#[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
pub struct Context<'a> {
    pub entities: EntityMap,
    pub internal_client: &'a Client,
    uri: &'a str,
    observers: RefCell<HashMap<String, Arc<EventObserver>>>,
    /// The names of the fail points, and the managers of their servers.
    fail_points: RefCell<Vec<(String, Manager)>>,
}

impl<'a> Context<'a> {
    /// `new Context($internalClient, $uri)`.
    pub fn new(internal_client: &'a Client, uri: &'a str) -> Self {
        Self {
            entities: EntityMap::default(),
            internal_client,
            uri,
            observers: RefCell::default(),
            fail_points: RefCell::default(),
        }
    }

    /// `createEntities($entities)`.
    pub fn create_entities(&self, entities: &[Value]) -> Checked {
        for entity in entities {
            let (kind, definition) = single(&object(entity)?)?;
            let o = object(&definition)?;
            let id = required(&o, "id", string)?;
            match kind.as_str() {
                "client" => self.create_client(&id, &o),
                // The extension without libmongocrypt.
                "clientEncryption" => {
                    let manager = self.internal_client.manager();
                    let created = manager.create_client_encryption(&PhpArray::new());
                    created.map(drop).map_err(Stop::from)
                }
                "database" => self.create_database(&id, &o),
                "collection" => self.create_collection(&id, &o),
                "session" => self.create_session(&id, &o),
                "bucket" => self.create_bucket(&id, &o),
                _ => fail(format!("Unsupported entity type: {kind}")),
            }?;
        }
        Ok(())
    }

    #[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
    fn create_client(&self, id: &str, o: &PhpArray) -> Checked {
        has_only_keys(
            o,
            &[
                "id",
                "uriOptions",
                "useMultipleMongoses",
                "observeEvents",
                "ignoreCommandMonitoringEvents",
                "observeSensitiveCommands",
                "serverApi",
                "storeEventsAsEntities",
            ],
        )?;
        optional(o, "useMultipleMongoses", boolean)?;
        let mut uri_options = optional(o, "uriOptions", object)?.unwrap_or_default();
        if let Some(tags) = field(&uri_options, "readPreferenceTags") {
            uri_options.insert("readPreferenceTags", read_preference_tags(&tags)?);
        }
        let mut driver_options = PhpArray::new();
        if let Some(events) = optional(o, "observeEvents", strings)? {
            let ignored = optional(o, "ignoreCommandMonitoringEvents", strings)?;
            let sensitive = optional(o, "observeSensitiveCommands", boolean)?;
            let observer = EventObserver::new(
                id,
                events,
                ignored.unwrap_or_default(),
                sensitive.unwrap_or(false),
            )?;
            self.observers
                .borrow_mut()
                .insert(id.to_owned(), Arc::new(observer));
            driver_options.insert("disableClientPersistence", Value::Bool(true));
        }
        if let Some(api) = optional(o, "serverApi", object)? {
            let api = ServerApi::new(
                &required(&api, "version", string)?,
                optional(&api, "strict", boolean)?,
                optional(&api, "deprecationErrors", boolean)?,
            )?;
            driver_options.insert("serverApi", api.object());
        }
        let client = Client::new(Some(self.uri), &uri_options, &driver_options)?;
        self.entities.set(id, Entity::Client(client), None)
    }

    fn create_database(&self, id: &str, o: &PhpArray) -> Checked {
        has_only_keys(o, &["id", "client", "databaseName", "databaseOptions"])?;
        let name = required(o, "databaseName", string)?;
        let parent = required(o, "client", string)?;
        let client = self.entities.client(&parent)?;
        let options = collection_or_database_options(o, "databaseOptions")?;
        let database = client.select_database(&name, &options)?;
        self.entities
            .set(id, Entity::Database(database), Some(&parent))
    }

    fn create_collection(&self, id: &str, o: &PhpArray) -> Checked {
        has_only_keys(
            o,
            &["id", "database", "collectionName", "collectionOptions"],
        )?;
        let name = required(o, "collectionName", string)?;
        let parent = required(o, "database", string)?;
        let database = self.entities.database(&parent)?;
        let options = collection_or_database_options(o, "collectionOptions")?;
        let collection = database.select_collection(&name, &options)?;
        self.entities
            .set(id, Entity::Collection(collection), Some(&parent))
    }

    fn create_session(&self, id: &str, o: &PhpArray) -> Checked {
        has_only_keys(o, &["id", "client", "sessionOptions"])?;
        let parent = required(o, "client", string)?;
        let client = self.entities.client(&parent)?;
        let mut options = optional(o, "sessionOptions", object)?.unwrap_or_default();
        has_only_keys(
            &options,
            &["causalConsistency", "defaultTransactionOptions", "snapshot"],
        )?;
        optional(&options, "causalConsistency", boolean)?;
        optional(&options, "snapshot", boolean)?;
        if let Some(transaction) = optional(&options, "defaultTransactionOptions", object)? {
            has_only_keys(
                &transaction,
                &[
                    "maxCommitTimeMS",
                    "readConcern",
                    "readPreference",
                    "writeConcern",
                ],
            )?;
            optional(&transaction, "maxCommitTimeMS", integer)?;
            let transaction = prepare_common_options(transaction)?;
            options.insert("defaultTransactionOptions", Value::Array(transaction));
        }
        let session = client.start_session(&options)?;
        self.entities
            .set(id, Entity::Session(session), Some(&parent))
    }

    fn create_bucket(&self, id: &str, o: &PhpArray) -> Checked {
        has_only_keys(o, &["id", "database", "bucketOptions"])?;
        let parent = required(o, "database", string)?;
        let database = self.entities.database(&parent)?;
        let options = optional(o, "bucketOptions", object)?.unwrap_or_default();
        has_only_keys(
            &options,
            &[
                "bucketName",
                "chunkSizeBytes",
                "disableMD5",
                "readConcern",
                "readPreference",
                "writeConcern",
            ],
        )?;
        optional(&options, "bucketName", string)?;
        optional(&options, "chunkSizeBytes", integer)?;
        let bucket = database.get_grid_fs_bucket(&prepare_common_options(options)?)?;
        self.entities.set(id, Entity::Bucket(bucket), Some(&parent))
    }

    /// `startEventObservers()`. An observer that listens already is not
    /// added again.
    pub fn start_event_observers(&self) {
        for observer in self.observers.borrow().values() {
            add_subscriber(observer.clone());
        }
    }

    /// `stopEventObservers()`.
    #[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
    pub fn stop_event_observers(&self) {
        for observer in self.observers.borrow().values() {
            remove_subscriber(&(Arc::clone(observer) as _));
        }
    }

    /// `getEventObserverForClient($id)`.
    #[expect(clippy::disallowed_types, reason = "the driver shares the subscriber")]
    pub fn event_observer(&self, client: &str) -> Checked<Arc<EventObserver>> {
        self.observers.borrow().get(client).map_or_else(
            || fail(format!("The client \"{client}\" has no event observer")),
            |observer| Ok(Arc::clone(observer)),
        )
    }

    /// `assertExpectedEventsForClients($expectedEventsForClients)`.
    pub fn check_events(&self, expected: &[Value]) -> Checked {
        check(!expected.is_empty(), || "expectEvents is empty".to_owned())?;
        for expected in expected {
            let o = object(expected)?;
            has_only_keys(&o, &["client", "events", "eventType", "ignoreExtraEvents"])?;
            let client = required(&o, "client", string)?;
            let observer = self.event_observer(&client)?;
            let kind = optional(&o, "eventType", string)?;
            check(kind.is_none_or(|kind| kind == "command"), || {
                "PHP has only command events".to_owned()
            })?;
            let events = required(&o, "events", list)?;
            let ignore = optional(&o, "ignoreExtraEvents", boolean)?.unwrap_or(false);
            observer.check(&events, ignore, &self.entities)?;
        }
        Ok(())
    }

    /// `configureFailPoint($failPoint, $server)`.
    pub fn configure_fail_point(&self, fail_point: &Value, manager: &Manager) -> Checked {
        let o = object(fail_point)?;
        let name = required(&o, "configureFailPoint", string)?;
        let Some(mode) = field(&o, "mode") else {
            return fail("The fail point has no mode");
        };
        manager.execute_command(
            "admin",
            &Command::new(fail_point, &PhpArray::new())?,
            &PhpArray::new(),
        )?;
        if string(&mode).ok().as_deref() != Some("off") {
            self.fail_points.borrow_mut().push((name, manager.clone()));
        }
        Ok(())
    }

    /// `disableFailPoints()`.
    pub fn disable_fail_points(&self) -> Checked {
        for (name, manager) in self.fail_points.take() {
            let off = php_array!["configureFailPoint" => name.as_str(), "mode" => "off"];
            let command = Command::new(&Value::Array(off), &PhpArray::new())?;
            let run = || manager.execute_command("admin", &command, &PhpArray::new());
            match run() {
                // The last operation can have closed the connection.
                Err(thrown) if exception::is_a(&thrown.class, exception::CONNECTION_EXCEPTION) => {
                    run()?;
                }
                result => drop(result?),
            }
        }
        Ok(())
    }
}

/// `prepareCollectionOrDatabaseOptions($options)`.
fn collection_or_database_options(o: &PhpArray, name: &str) -> Checked<PhpArray> {
    let options = optional(o, name, object)?.unwrap_or_default();
    if field(&options, "timeoutMS").is_some() {
        return Err(Stop::Incomplete(
            "CSOT is not yet implemented (PHPC-1760)".to_owned(),
        ));
    }
    has_only_keys(&options, &["readConcern", "readPreference", "writeConcern"])?;
    prepare_common_options(options)
}

/// `convertReadPreferenceTags($readPreferenceTags)`: `"dc:ny,rack:1"` is a
/// set with two tags.
fn read_preference_tags(tags: &Value) -> Checked<Value> {
    let sets = match tags {
        Value::Array(sets) => sets.values().map(string).collect::<Checked<Vec<_>>>()?,
        one => vec![string(one)?],
    };
    let sets = sets.iter().map(|set| {
        let tags = set.split(',').filter_map(|tag| tag.split_once(':'));
        Value::Array(PhpArray::list(
            tags.map(|(key, value)| Value::Array(php_array![key => value])),
        ))
    });
    Ok(Value::Array(PhpArray::list(sets)))
}

/// `->toArray()[0]` of a command's cursor, as an array.
pub fn first_reply(client: &Client, database: &str, command: PhpArray) -> Checked<PhpArray> {
    let cursor = client
        .select_database(database, &PhpArray::new())?
        .command(&Value::Array(command), &PhpArray::new())?;
    cursor.to_array()?.first().map_or_else(
        || fail("The command has no reply"),
        |reply| Ok(to_array(reply)),
    )
}
