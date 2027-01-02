//! `MongoDB\Driver\ReadConcern`.
//!
//! Upstream: none

use mongodb::bson;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

/// `MongoDB\Driver\ReadConcern`: a level, or the server's default.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadConcern {
    level: Option<String>,
}

impl ReadConcern {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\ReadConcern";
    /// `ReadConcern::LOCAL`: the newest data of the server that answers; it can
    /// be rolled back.
    pub const LOCAL: &'static str = "local";
    /// `ReadConcern::MAJORITY`: data that most members of the replica set have.
    pub const MAJORITY: &'static str = "majority";
    /// `ReadConcern::LINEARIZABLE`: data that includes all majority writes that
    /// ended before the read started.
    pub const LINEARIZABLE: &'static str = "linearizable";
    /// `ReadConcern::AVAILABLE`: as `LOCAL`, and on a sharded cluster it can
    /// include orphaned documents.
    pub const AVAILABLE: &'static str = "available";
    /// `ReadConcern::SNAPSHOT`: majority data of one point in time.
    pub const SNAPSHOT: &'static str = "snapshot";

    /// `new ReadConcern($level)`: `None` leaves the level to the server.
    pub fn new(level: Option<&str>) -> Self {
        Self {
            level: level.map(str::to_owned),
        }
    }

    /// `getLevel()`: `None` when the server decides.
    pub fn level(&self) -> Option<&str> {
        self.level.as_deref()
    }

    /// `isDefault()`: no level was set.
    pub const fn is_default(&self) -> bool {
        self.level.is_none()
    }

    /// The `readConcern` document of a command.
    pub(crate) fn to_document(&self) -> bson::Document {
        let mut document = bson::Document::new();
        if let Some(level) = &self.level {
            document.insert("level", level.as_str());
        }
        document
    }

    /// The read concern as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for ReadConcern {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([(
            "level",
            self.level.as_deref().map_or(Value::Null, Value::from),
        )])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getlevel" => self.level.as_deref().map_or(Value::Null, Value::from),
            "isdefault" => Value::Bool(self.is_default()),
            _ => return None,
        }))
    }
}
