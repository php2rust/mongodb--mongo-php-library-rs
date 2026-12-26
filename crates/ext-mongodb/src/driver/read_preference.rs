//! `MongoDB\Driver\ReadPreference`.
//!
//! Upstream: none

use mongodb::options::{
    ReadPreference as DriverReadPreference, ReadPreferenceOptions, SelectionCriteria,
};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::exception;

/// `MongoDB\Driver\ReadPreference`: a mode, tag sets and a staleness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadPreference {
    mode: &'static str,
    max_staleness_seconds: i64,
}

impl Default for ReadPreference {
    fn default() -> Self {
        Self {
            mode: Self::PRIMARY,
            max_staleness_seconds: -1,
        }
    }
}

impl ReadPreference {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\ReadPreference";
    /// `ReadPreference::PRIMARY`.
    pub const PRIMARY: &'static str = "primary";
    /// `ReadPreference::PRIMARY_PREFERRED`.
    pub const PRIMARY_PREFERRED: &'static str = "primaryPreferred";
    /// `ReadPreference::SECONDARY`.
    pub const SECONDARY: &'static str = "secondary";
    /// `ReadPreference::SECONDARY_PREFERRED`.
    pub const SECONDARY_PREFERRED: &'static str = "secondaryPreferred";
    /// `ReadPreference::NEAREST`.
    pub const NEAREST: &'static str = "nearest";

    /// `new ReadPreference($mode)`: the mode's name, without case.
    pub fn new(mode: &str) -> Result<Self, Thrown> {
        let mode = [
            Self::PRIMARY,
            Self::PRIMARY_PREFERRED,
            Self::SECONDARY,
            Self::SECONDARY_PREFERRED,
            Self::NEAREST,
        ]
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(mode))
        .ok_or_else(|| exception::invalid_argument(format!("Invalid mode: '{mode}'")))?;
        Ok(Self {
            mode,
            max_staleness_seconds: -1,
        })
    }

    /// `getModeString()`.
    pub const fn mode(&self) -> &'static str {
        self.mode
    }

    /// The driver's selection criteria.
    pub(crate) fn criteria(&self) -> SelectionCriteria {
        let options = None::<ReadPreferenceOptions>;
        SelectionCriteria::ReadPreference(match self.mode {
            Self::PRIMARY_PREFERRED => DriverReadPreference::PrimaryPreferred { options },
            Self::SECONDARY => DriverReadPreference::Secondary { options },
            Self::SECONDARY_PREFERRED => DriverReadPreference::SecondaryPreferred { options },
            Self::NEAREST => DriverReadPreference::Nearest { options },
            _ => DriverReadPreference::Primary,
        })
    }

    /// The read preference as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

impl PhpObject for ReadPreference {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("mode", Value::from(self.mode)),
            ("tags", Value::Null),
            (
                "maxStalenessSeconds",
                Value::Int(self.max_staleness_seconds),
            ),
            ("hedge", Value::Null),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getmodestring" => Value::from(self.mode),
            "gettagsets" => Value::Array(PhpArray::new()),
            "getmaxstalenessseconds" => Value::Int(self.max_staleness_seconds),
            _ => return None,
        }))
    }
}
