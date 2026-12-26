//! `MongoDB\BSON\UTCDateTime`.
//!
//! Upstream: none

use std::cmp;

use php2rs_compatibility_tools::value::datetime::{DateTime, DateTimeImmutable, TimeZone};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value, clock};

use crate::exception;

/// `MongoDB\BSON\UTCDateTime`: milliseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UtcDateTime(i64);

impl UtcDateTime {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\BSON\\UTCDateTime";

    /// The date `milliseconds` after the epoch.
    pub const fn from_millis(milliseconds: i64) -> Self {
        Self(milliseconds)
    }

    /// `new UTCDateTime()`: now.
    pub fn now() -> Self {
        // microtime() is a float of seconds; libbson reads the clock in
        // milliseconds too.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "milliseconds since the epoch fit an i64 for any real clock"
        )]
        Self((clock::microtime() * 1000.0).floor() as i64)
    }

    /// `new UTCDateTime($milliseconds)`: `null` (now), an integer, an
    /// `Int64` or a `DateTimeInterface` (its microseconds truncated).
    pub fn new(milliseconds: &Value) -> Result<Self, Thrown> {
        match milliseconds {
            Value::Null => Ok(Self::now()),
            Value::Int(ms) => Ok(Self(*ms)),
            Value::Object(object) => {
                if let Some(int) = object.downcast_ref::<super::Int64>() {
                    return Ok(Self(int.value()));
                }
                date_of(&**object)
                    .map(|date| {
                        Self(date.timestamp() * 1000 + i64::from(date.microsecond()) / 1000)
                    })
                    .ok_or_else(|| {
                        exception::invalid_argument(format!(
                            "Expected instance of DateTimeInterface or MongoDB\\BSON\\Int64, {} given",
                            object.class()
                        ))
                    })
            }
            other => Err(exception::invalid_argument(format!(
                "Expected integer or object, {} given",
                other.debug_type()
            ))),
        }
    }

    /// The milliseconds.
    pub const fn millis(self) -> i64 {
        self.0
    }

    /// The instant as a date in UTC (offset `+00:00`).
    pub fn date(self) -> DateTimeImmutable {
        let seconds = self.0.div_euclid(1000);
        let millis = self.0.rem_euclid(1000);
        DateTimeImmutable::from_timestamp(
            seconds,
            u32::try_from(millis * 1000).unwrap_or(0),
            TimeZone::Offset(0),
        )
    }

    /// `toDateTime()`.
    pub fn to_date_time(self) -> Value {
        DateTime::object(self.date())
    }

    /// `toDateTimeImmutable()`.
    pub fn to_date_time_immutable(self) -> Value {
        self.date().object()
    }

    /// The date as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

/// The date of a `DateTime`, a `DateTimeImmutable` or an object of a class
/// extending one.
pub fn date_of(object: &dyn PhpObject) -> Option<DateTimeImmutable> {
    if let Some(date) = object.downcast_ref::<DateTimeImmutable>() {
        return Some(date.clone());
    }
    if let Some(date) = object.downcast_ref::<DateTime>() {
        return Some(date.get());
    }
    object.internal_parent().and_then(date_of)
}

impl PhpObject for UtcDateTime {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("milliseconds", Value::from(self.0.to_string()))])
    }

    fn instance_of(&self, class: &str) -> bool {
        super::instance_of(Some("MongoDB\\BSON\\UTCDateTimeInterface"), class)
            || class
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(PhpString::from(self.0.to_string()))
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        let long = PhpArray::from_iter([("$numberLong", Value::from(self.0.to_string()))]);
        Some(Ok(Value::Array(PhpArray::from_iter([(
            "$date",
            Value::Array(long),
        )]))))
    }

    fn methods(&self) -> Vec<String> {
        [
            "toDateTime",
            "toDateTimeImmutable",
            "jsonSerialize",
            "__toString",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "todatetime" => Some(Ok(self.to_date_time())),
            "todatetimeimmutable" => Some(Ok(self.to_date_time_immutable())),
            "__tostring" => Some(Ok(Value::from(self.0.to_string()))),
            "jsonserialize" => self.json_serialize(),
            _ => None,
        }
    }

    fn compare_to(&self, other: &dyn PhpObject) -> Option<cmp::Ordering> {
        other
            .downcast_ref::<Self>()
            .map(|other| self.0.cmp(&other.0))
    }
}
