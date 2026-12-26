//! `MongoDB\Tests\UnifiedSpecTests\EntityMap`: the clients, the databases
//! and the other values that a test names.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/EntityMap.php

use std::cell::RefCell;
use std::collections::HashMap;
#[expect(
    clippy::disallowed_types,
    reason = "a copy of a change stream entity is the same change stream"
)]
use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;
use php2rs_ext_mongodb::driver::{Cursor, Session};
use php2rs_mongodb_mongodb::gridfs::Bucket;
use php2rs_mongodb_mongodb::{ChangeStream, Client, Collection, Database};

use crate::util::{Checked, fail};

/// A named value of a test.
#[derive(Debug, Clone)]
#[expect(
    clippy::disallowed_types,
    clippy::large_enum_variant,
    reason = "a copy of a change stream entity is the same change stream; a test has few entities"
)]
pub enum Entity {
    Client(Client),
    Database(Database),
    Collection(Collection),
    Session(Session),
    Bucket(Bucket),
    ChangeStream(Rc<RefCell<ChangeStream>>),
    Cursor(Cursor),
    Value(Value),
}

impl Entity {
    /// The class name, without its namespace.
    pub fn class(&self) -> String {
        match self {
            Self::Client(_) => "Client".to_owned(),
            Self::Database(_) => "Database".to_owned(),
            Self::Collection(_) => "Collection".to_owned(),
            Self::Session(_) => "Session".to_owned(),
            Self::Bucket(_) => "Bucket".to_owned(),
            Self::ChangeStream(_) => "ChangeStream".to_owned(),
            Self::Cursor(_) => "Cursor".to_owned(),
            Self::Value(value) => value.debug_type(),
        }
    }
}

#[derive(Debug)]
struct Entry {
    entity: Entity,
    parent: Option<String>,
}

/// The entities of a test.
#[derive(Debug, Default)]
pub struct EntityMap {
    entries: RefCell<HashMap<String, Entry>>,
    /// The session identifiers, which a session does not give after its
    /// end.
    lsids: RefCell<HashMap<String, Value>>,
}

impl EntityMap {
    /// `offsetExists($id)`.
    pub fn contains(&self, id: &str) -> bool {
        self.entries.borrow().contains_key(id)
    }

    /// `offsetGet($id)`.
    pub fn get(&self, id: &str) -> Checked<Entity> {
        self.entries.borrow().get(id).map_or_else(
            || fail(format!("No entity is defined for \"{id}\"")),
            |entry| Ok(entry.entity.clone()),
        )
    }

    /// `set($id, $value, $parentId)`.
    pub fn set(&self, id: &str, entity: Entity, parent: Option<&str>) -> Checked {
        if self.contains(id) {
            return fail(format!(
                "Entity already exists for \"{id}\" and cannot be replaced"
            ));
        }
        if let Entity::Session(session) = &entity {
            let lsid = session.logical_session_id()?;
            self.lsids.borrow_mut().insert(id.to_owned(), lsid);
        }
        let parent = parent.map(str::to_owned);
        self.entries
            .borrow_mut()
            .insert(id.to_owned(), Entry { entity, parent });
        Ok(())
    }

    /// `closeCursor($cursorId)`.
    pub fn close_cursor(&self, id: &str) -> Checked {
        match self.get(id)? {
            Entity::Cursor(_) => {
                let closed = self.entries.borrow_mut().remove(id);
                drop(closed);
                Ok(())
            }
            other => wrong_class(id, &other, "Cursor"),
        }
    }

    /// The entity `id` as a value.
    pub fn value(&self, id: &str) -> Checked<Value> {
        match self.get(id)? {
            Entity::Value(value) => Ok(value),
            other => wrong_class(id, &other, "BSON value"),
        }
    }

    /// `getClient($clientId)`.
    pub fn client(&self, id: &str) -> Checked<Client> {
        match self.get(id)? {
            Entity::Client(client) => Ok(client),
            other => wrong_class(id, &other, "Client"),
        }
    }

    /// `getDatabase($databaseId)`.
    pub fn database(&self, id: &str) -> Checked<Database> {
        match self.get(id)? {
            Entity::Database(database) => Ok(database),
            other => wrong_class(id, &other, "Database"),
        }
    }

    /// `getSession($sessionId)`.
    pub fn session(&self, id: &str) -> Checked<Session> {
        match self.get(id)? {
            Entity::Session(session) => Ok(session),
            other => wrong_class(id, &other, "Session"),
        }
    }

    /// `getLogicalSessionId($sessionId)`.
    pub fn logical_session_id(&self, id: &str) -> Checked<Value> {
        self.lsids.borrow().get(id).map_or_else(
            || fail(format!("No session is defined for \"{id}\"")),
            |lsid| Ok(lsid.clone()),
        )
    }

    /// `getRootClientIdOf($id)`.
    pub fn root_client_of(&self, id: &str) -> Option<String> {
        let entries = self.entries.borrow();
        let mut entry = entries.get(id)?;
        let mut root = id;
        while let Some(parent) = &entry.parent {
            root = parent;
            entry = entries.get(parent)?;
        }
        matches!(entry.entity, Entity::Client(_)).then(|| root.to_owned())
    }
}

fn wrong_class<T>(id: &str, entity: &Entity, expected: &str) -> Checked<T> {
    fail(format!(
        "The entity \"{id}\" is a {}, not a {expected}",
        entity.class()
    ))
}

impl Drop for EntityMap {
    fn drop(&mut self) {
        for entry in self.entries.get_mut().values() {
            if let Entity::Session(session) = &entry.entity {
                session.end_session();
            }
        }
    }
}
