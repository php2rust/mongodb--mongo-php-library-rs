//! `MongoDB\Driver\WriteConcern`.
//!
//! Upstream: none

use std::time::Duration;

use mongodb::bson::{self, Bson};
use mongodb::options::{Acknowledgment, WriteConcern as DriverWriteConcern};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::exception;

/// The `w` of a write concern: a number of nodes or a tag set name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WValue {
    /// A number of nodes (`-3` to ...; `0` is unacknowledged).
    Nodes(i64),
    /// `"majority"` or a tag set name.
    Tag(String),
}

/// `MongoDB\Driver\WriteConcern`: which servers must confirm a write.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WriteConcern {
    w: Option<WValue>,
    wtimeout: i64,
    journal: Option<bool>,
}

impl WriteConcern {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\WriteConcern";
    /// `WriteConcern::MAJORITY`: most members of the replica set.
    pub const MAJORITY: &'static str = "majority";

    /// `new WriteConcern($w, $wtimeout, $journal)`: `w` is the number of
    /// servers, `"majority"` or the name of a tag set; `wtimeout` is in
    /// milliseconds, 0 for no limit; `journal` asks for a confirmation after
    /// the write is in the journal.
    pub fn new(w: &Value, wtimeout: Option<i64>, journal: Option<bool>) -> Result<Self, Thrown> {
        let w = match w {
            Value::Int(nodes) if *nodes < -3 => {
                return Err(exception::invalid_argument(format!(
                    "Expected w to be >= -3, {nodes} given"
                )));
            }
            // libmongoc's constants for the default and the majority.
            Value::Int(-2) => None,
            Value::Int(-3) => Some(WValue::Tag(Self::MAJORITY.to_owned())),
            Value::Int(nodes) => Some(WValue::Nodes(*nodes)),
            Value::String(tag) => Some(WValue::Tag(tag.to_string_lossy().into_owned())),
            other => {
                return Err(exception::invalid_argument(format!(
                    "Expected w to be integer or string, {} given",
                    other.debug_type()
                )));
            }
        };
        let wtimeout = wtimeout.unwrap_or(0);
        if wtimeout < 0 {
            return Err(exception::invalid_argument(format!(
                "Expected wtimeout to be >= 0, {wtimeout} given"
            )));
        }
        if journal == Some(true) && w == Some(WValue::Nodes(0)) {
            return Err(exception::invalid_argument(
                "Cannot enable journaling when using w = 0",
            ));
        }
        Ok(Self {
            w,
            wtimeout,
            journal,
        })
    }

    /// The write concern of a connection string (`w`, `wtimeoutMS`,
    /// `journal`); the default when none is given.
    pub(crate) const fn from_parts(
        w: Option<WValue>,
        wtimeout: i64,
        journal: Option<bool>,
    ) -> Self {
        Self {
            w,
            wtimeout,
            journal,
        }
    }

    /// `getW()`: `None` when it was not set.
    pub const fn w(&self) -> Option<&WValue> {
        self.w.as_ref()
    }

    /// `getWtimeout()`: in milliseconds, 0 for no limit.
    pub const fn wtimeout(&self) -> i64 {
        self.wtimeout
    }

    /// `getJournal()`: `None` when it was not set.
    pub const fn journal(&self) -> Option<bool> {
        self.journal
    }

    /// `isDefault()`: nothing was set.
    pub const fn is_default(&self) -> bool {
        self.w.is_none() && self.wtimeout == 0 && self.journal.is_none()
    }

    /// Whether the server acknowledges writes.
    pub fn is_acknowledged(&self) -> bool {
        !matches!(self.w, Some(WValue::Nodes(0 | -1))) || self.journal == Some(true)
    }

    /// `getW()` as a PHP value.
    pub fn w_value(&self) -> Value {
        match &self.w {
            None => Value::Null,
            Some(WValue::Nodes(nodes)) => Value::Int(*nodes),
            Some(WValue::Tag(tag)) => Value::from(tag.as_str()),
        }
    }

    /// The `writeConcern` document of a command.
    pub(crate) fn to_document(&self) -> bson::Document {
        let mut document = bson::Document::new();
        match &self.w {
            Some(WValue::Nodes(nodes)) => {
                document.insert(
                    "w",
                    i32::try_from(*nodes).map_or(Bson::Int64(*nodes), Bson::Int32),
                );
            }
            Some(WValue::Tag(tag)) => {
                document.insert("w", tag.as_str());
            }
            None => {}
        }
        if let Some(journal) = self.journal {
            document.insert("j", journal);
        }
        if self.wtimeout != 0 {
            document.insert("wtimeout", self.wtimeout);
        }
        document
    }

    /// The driver's write concern.
    pub(crate) fn driver(&self) -> DriverWriteConcern {
        let mut concern = DriverWriteConcern::default();
        concern.w = self.w.as_ref().map(|w| match w {
            WValue::Nodes(nodes) => {
                Acknowledgment::Nodes(u32::try_from(*nodes).unwrap_or_default())
            }
            WValue::Tag(tag) => Acknowledgment::from(tag.as_str()),
        });
        concern.w_timeout = u64::try_from(self.wtimeout)
            .ok()
            .filter(|ms| *ms > 0)
            .map(Duration::from_millis);
        concern.journal = self.journal;
        concern
    }

    /// The write concern as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for WriteConcern {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("w", self.w_value()),
            ("j", self.journal.map_or(Value::Null, Value::Bool)),
            ("wtimeout", Value::Int(self.wtimeout)),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getw" => self.w_value(),
            "getwtimeout" => Value::Int(self.wtimeout),
            "getjournal" => self.journal.map_or(Value::Null, Value::Bool),
            "isdefault" => Value::Bool(self.is_default()),
            _ => return None,
        }))
    }
}
