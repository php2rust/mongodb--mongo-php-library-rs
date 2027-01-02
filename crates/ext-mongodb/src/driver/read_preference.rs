//! `MongoDB\Driver\ReadPreference`.
//!
//! Upstream: none

use std::collections::HashMap;
use std::time::Duration;

use mongodb::bson::{self, Bson};
use mongodb::options::{
    HedgedReadOptions, ReadPreference as DriverReadPreference, ReadPreferenceOptions,
    SelectionCriteria,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value, ops};

use crate::bson::{TypeMap, from_php, to_php};
use crate::exception;

/// `MongoDB\Driver\ReadPreference`: a mode, tag sets and a staleness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadPreference {
    mode: &'static str,
    tag_sets: Vec<bson::Document>,
    max_staleness_seconds: i64,
    hedge: Option<bson::Document>,
}

impl Default for ReadPreference {
    fn default() -> Self {
        Self::of_mode(Self::PRIMARY)
    }
}

impl ReadPreference {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Driver\\ReadPreference";
    /// `ReadPreference::PRIMARY`: only the primary server.
    pub const PRIMARY: &'static str = "primary";
    /// `ReadPreference::PRIMARY_PREFERRED`: a secondary when there is no
    /// primary.
    pub const PRIMARY_PREFERRED: &'static str = "primaryPreferred";
    /// `ReadPreference::SECONDARY`: only secondary servers.
    pub const SECONDARY: &'static str = "secondary";
    /// `ReadPreference::SECONDARY_PREFERRED`: the primary when there is no
    /// secondary.
    pub const SECONDARY_PREFERRED: &'static str = "secondaryPreferred";
    /// `ReadPreference::NEAREST`: a server with a low network delay, primary or
    /// secondary.
    pub const NEAREST: &'static str = "nearest";
    /// `ReadPreference::NO_MAX_STALENESS`: no limit.
    pub const NO_MAX_STALENESS: i64 = -1;
    /// `ReadPreference::SMALLEST_MAX_STALENESS_SECONDS`: the lowest limit that
    /// is permitted.
    pub const SMALLEST_MAX_STALENESS_SECONDS: i64 = 90;

    const fn of_mode(mode: &'static str) -> Self {
        Self {
            mode,
            tag_sets: Vec::new(),
            max_staleness_seconds: Self::NO_MAX_STALENESS,
            hedge: None,
        }
    }

    /// `new ReadPreference($mode)`: the mode's name, without case.
    pub fn new(mode: &str) -> Result<Self, Thrown> {
        [
            Self::PRIMARY,
            Self::PRIMARY_PREFERRED,
            Self::SECONDARY,
            Self::SECONDARY_PREFERRED,
            Self::NEAREST,
        ]
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(mode))
        .map(Self::of_mode)
        .ok_or_else(|| exception::invalid_argument(format!("Invalid mode: '{mode}'")))
    }

    /// `new ReadPreference($mode, $tagSets, $options)`: `options` has
    /// `maxStalenessSeconds` and `hedge`.
    pub fn with_options(
        mode: &str,
        tag_sets: Option<&PhpArray>,
        options: &PhpArray,
    ) -> Result<Self, Thrown> {
        let mut preference = Self::new(mode)?;
        let primary = preference.mode == Self::PRIMARY;
        if let Some(tag_sets) = tag_sets.filter(|tag_sets| !tag_sets.is_empty()) {
            if primary {
                return Err(exception::invalid_argument(
                    "tagSets may not be used with primary mode",
                ));
            }
            for tags in tag_sets.values() {
                if !matches!(tags, Value::Array(_) | Value::Object(_)) {
                    return Err(exception::invalid_argument(
                        "tagSets must be an array of zero or more documents",
                    ));
                }
                preference.tag_sets.push(from_php(tags)?);
            }
        }
        if let Some(seconds) = options.get(&Key::from("maxStalenessSeconds")) {
            let seconds = ops::to_int(seconds);
            if seconds != Self::NO_MAX_STALENESS {
                if primary {
                    return Err(exception::invalid_argument(
                        "maxStalenessSeconds may not be used with primary mode",
                    ));
                }
                if seconds < Self::SMALLEST_MAX_STALENESS_SECONDS {
                    return Err(exception::invalid_argument(format!(
                        "Expected maxStalenessSeconds to be >= {}, {seconds} given",
                        Self::SMALLEST_MAX_STALENESS_SECONDS
                    )));
                }
            }
            preference.max_staleness_seconds = seconds;
        }
        if let Some(hedge) = options.get(&Key::from("hedge")) {
            if primary {
                return Err(exception::invalid_argument(
                    "hedge may not be used with primary mode",
                ));
            }
            if !matches!(hedge, Value::Array(_) | Value::Object(_)) {
                return Err(exception::invalid_argument(format!(
                    "hedge must be an array or object, {} given",
                    hedge.debug_type()
                )));
            }
            preference.hedge = Some(from_php(hedge)?);
        }
        Ok(preference)
    }

    /// The read preference of a driver's one.
    pub(crate) fn from_driver(preference: &DriverReadPreference) -> Self {
        let (mode, options) = match preference {
            DriverReadPreference::PrimaryPreferred { options } => {
                (Self::PRIMARY_PREFERRED, options)
            }
            DriverReadPreference::Secondary { options } => (Self::SECONDARY, options),
            DriverReadPreference::SecondaryPreferred { options } => {
                (Self::SECONDARY_PREFERRED, options)
            }
            DriverReadPreference::Nearest { options } => (Self::NEAREST, options),
            // Primary, and modes added later.
            _ => (Self::PRIMARY, &None),
        };
        let mut own = Self::of_mode(mode);
        if let Some(options) = options {
            own.tag_sets = options
                .tag_sets
                .iter()
                .flatten()
                .map(|tags| {
                    let mut tags: Vec<_> = tags.iter().collect();
                    tags.sort_unstable();
                    tags.into_iter()
                        .map(|(name, value)| (name.clone(), Bson::from(value.as_str())))
                        .collect()
                })
                .collect();
            if let Some(staleness) = options.max_staleness {
                own.max_staleness_seconds = i64::try_from(staleness.as_secs()).unwrap_or(i64::MAX);
            }
        }
        own
    }

    /// `getModeString()`.
    pub const fn mode(&self) -> &'static str {
        self.mode
    }

    /// `getMaxStalenessSeconds()`.
    pub const fn max_staleness_seconds(&self) -> i64 {
        self.max_staleness_seconds
    }

    /// The driver's selection criteria.
    pub(crate) fn criteria(&self) -> SelectionCriteria {
        let mut options = ReadPreferenceOptions::default();
        if !self.tag_sets.is_empty() {
            options.tag_sets = Some(
                self.tag_sets
                    .iter()
                    .map(|tags| {
                        tags.iter()
                            .filter_map(|(name, value)| {
                                Some((name.clone(), value.as_str()?.to_owned()))
                            })
                            .collect::<HashMap<_, _>>()
                    })
                    .collect(),
            );
        }
        options.max_staleness = u64::try_from(self.max_staleness_seconds)
            .ok()
            .map(Duration::from_secs);
        if let Some(hedge) = &self.hedge {
            #[expect(deprecated, reason = "PHP's extension has the option too")]
            {
                options.hedge = hedge
                    .get_bool("enabled")
                    .ok()
                    .map(|enabled| HedgedReadOptions::builder().enabled(enabled).build());
            }
        }
        let options = (options != ReadPreferenceOptions::default()).then_some(options);
        SelectionCriteria::ReadPreference(match self.mode {
            Self::PRIMARY_PREFERRED => DriverReadPreference::PrimaryPreferred { options },
            Self::SECONDARY => DriverReadPreference::Secondary { options },
            Self::SECONDARY_PREFERRED => DriverReadPreference::SecondaryPreferred { options },
            Self::NEAREST => DriverReadPreference::Nearest { options },
            _ => DriverReadPreference::Primary,
        })
    }

    /// `getTagSets()`.
    pub fn tag_sets(&self) -> Result<PhpArray, Thrown> {
        self.tag_sets
            .iter()
            .map(|tags| to_php(tags, &TypeMap::all_arrays()))
            .collect::<Result<Vec<_>, _>>()
            .map(PhpArray::list)
    }

    /// The read preference as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }

    /// The documents of `tags` and `hedge` in `var_dump()`.
    fn dumped(document: &bson::Document) -> Value {
        to_php(document, &TypeMap::default()).unwrap_or_default()
    }
}

impl PhpObject for ReadPreference {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("mode", Value::from(self.mode)),
            (
                "tags",
                if self.tag_sets.is_empty() {
                    Value::Null
                } else {
                    Value::Array(PhpArray::list(self.tag_sets.iter().map(Self::dumped)))
                },
            ),
            (
                "maxStalenessSeconds",
                Value::Int(self.max_staleness_seconds),
            ),
            (
                "hedge",
                self.hedge.as_ref().map_or(Value::Null, Self::dumped),
            ),
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getmodestring" => Value::from(self.mode),
            "gettagsets" => return Some(self.tag_sets().map(Value::Array)),
            "getmaxstalenessseconds" => Value::Int(self.max_staleness_seconds),
            "gethedge" => self.hedge.as_ref().map_or(Value::Null, Self::dumped),
            _ => return None,
        }))
    }
}
