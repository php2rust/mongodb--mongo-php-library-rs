//! The enums and interfaces of the builder (`MongoDB\Builder\Type`), and
//! the check of a value against a PHP union type.
//!
//! Upstream: mongodb/mongodb src/Builder/Type/AccumulatorInterface.php src/Builder/Type/DictionaryInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/ExpressionInterface.php src/Builder/Type/FieldPathInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/FieldQueryInterface.php src/Builder/Type/GeometryInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/InputStageInterface.php src/Builder/Type/OperatorExpressionInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/OperatorInterface.php src/Builder/Type/Optional.php
//! Upstream: mongodb/mongodb src/Builder/Type/OutputStageInterface.php src/Builder/Type/QueryInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/SearchOperatorInterface.php src/Builder/Type/Sort.php
//! Upstream: mongodb/mongodb src/Builder/Type/StageInterface.php src/Builder/Type/SwitchBranchInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/TimeUnit.php src/Builder/Type/UpdateInterface.php
//! Upstream: mongodb/mongodb src/Builder/Type/UpdateStageInterface.php src/Builder/Type/WindowInterface.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToAny.php src/Builder/Expression/ResolvesToArray.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToBinData.php src/Builder/Expression/ResolvesToBool.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToDate.php src/Builder/Expression/ResolvesToDecimal.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToDouble.php src/Builder/Expression/ResolvesToInt.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToJavascript.php src/Builder/Expression/ResolvesToLong.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToNull.php src/Builder/Expression/ResolvesToNumber.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToObject.php src/Builder/Expression/ResolvesToObjectId.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToRegex.php src/Builder/Expression/ResolvesToString.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ResolvesToTimestamp.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::{EnumCase, is_instance};
use php2rs_compatibility_tools::value::{PhpObject, Thrown, Value};
use php2rs_ext_mongodb::exception::{Hierarchy, is_a_in};

/// `MongoDB\Builder\Type\Optional`: the value of an argument that is not
/// given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Optional {
    /// The argument value is not set.
    Undefined,
}

impl Optional {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Type\\Optional";
}

impl From<Optional> for Value {
    fn from(_: Optional) -> Self {
        Self::Object(EnumCase::new(Optional::CLASS, "Undefined", None).object())
    }
}

/// `$value === Optional::Undefined`.
pub fn is_undefined(value: &Value) -> bool {
    enum_case(value).is_some_and(|case| case.class() == Optional::CLASS)
}

/// `MongoDB\Builder\Type\Sort`: a sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sort {
    /// Ascending (`1`).
    Asc,
    /// Descending (`-1`).
    Desc,
    /// By the text score (`{$meta: "textScore"}`).
    TextScore,
}

impl Sort {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Type\\Sort";

    const ALL: [Self; 3] = [Self::Asc, Self::Desc, Self::TextScore];

    const fn name(self) -> &'static str {
        match self {
            Self::Asc => "Asc",
            Self::Desc => "Desc",
            Self::TextScore => "TextScore",
        }
    }

    /// `getValue()`.
    pub fn value(self) -> Value {
        match self {
            Self::Asc => Value::Int(1),
            Self::Desc => Value::Int(-1),
            Self::TextScore => Value::Array(php_array!["$meta" => "textScore"]),
        }
    }
}

impl From<Sort> for Value {
    fn from(sort: Sort) -> Self {
        Self::Object(EnumCase::new(Sort::CLASS, sort.name(), None).object())
    }
}

/// `MongoDB\Builder\Type\TimeUnit`: a unit of time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeUnit {
    /// `year`.
    Year,
    /// `quarter`.
    Quarter,
    /// `week`.
    Week,
    /// `month`.
    Month,
    /// `day`.
    Day,
    /// `hour`.
    Hour,
    /// `minute`.
    Minute,
    /// `second`.
    Second,
    /// `millisecond`.
    Millisecond,
}

impl TimeUnit {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Type\\TimeUnit";

    const fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Year => ("Year", "year"),
            Self::Quarter => ("Quarter", "quarter"),
            Self::Week => ("Week", "week"),
            Self::Month => ("Month", "month"),
            Self::Day => ("Day", "day"),
            Self::Hour => ("Hour", "hour"),
            Self::Minute => ("Minute", "minute"),
            Self::Second => ("Second", "second"),
            Self::Millisecond => ("Millisecond", "millisecond"),
        }
    }

    /// `$this->value`, which `getValue()` returns.
    pub const fn value(self) -> &'static str {
        self.names().1
    }
}

impl From<TimeUnit> for Value {
    fn from(unit: TimeUnit) -> Self {
        let (name, value) = unit.names();
        Self::Object(EnumCase::new(TimeUnit::CLASS, name, Some(value.into())).object())
    }
}

fn enum_case(value: &Value) -> Option<&EnumCase> {
    value.as_object()?.downcast_ref::<EnumCase>()
}

/// `$value->getValue()` of a `DictionaryInterface`: the builder's enums or
/// another object with the interface.
pub fn dictionary_value(value: &Value) -> Option<Result<Value, Thrown>> {
    if let Some(case) = enum_case(value) {
        return match case.class() {
            Sort::CLASS => Sort::ALL
                .into_iter()
                .find(|sort| sort.name() == case.name())
                .map(|sort| Ok(sort.value())),
            TimeUnit::CLASS => case.value().cloned().map(Ok),
            _ => None,
        };
    }
    let object = value.as_object()?;
    is_instance(&**object, DICTIONARY_INTERFACE)
        .then(|| object.call_method("getValue", &[]))
        .flatten()
}

/// `MongoDB\Builder\Type\DictionaryInterface`.
pub const DICTIONARY_INTERFACE: &str = "MongoDB\\Builder\\Type\\DictionaryInterface";
/// `MongoDB\Builder\Type\FieldPathInterface`.
pub const FIELD_PATH_INTERFACE: &str = "MongoDB\\Builder\\Type\\FieldPathInterface";
/// `MongoDB\Builder\Type\FieldQueryInterface`.
pub const FIELD_QUERY_INTERFACE: &str = "MongoDB\\Builder\\Type\\FieldQueryInterface";
/// `MongoDB\Builder\Type\QueryInterface`.
pub const QUERY_INTERFACE: &str = "MongoDB\\Builder\\Type\\QueryInterface";
/// `MongoDB\Builder\Type\WindowInterface`.
pub const WINDOW_INTERFACE: &str = "MongoDB\\Builder\\Type\\WindowInterface";

/// The interfaces (and enums) with their parents.
static INTERFACES: Hierarchy = &[
    (
        FIELD_PATH_INTERFACE,
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Type\\InputStageInterface",
        &["MongoDB\\Builder\\Type\\StageInterface"],
    ),
    (
        "MongoDB\\Builder\\Type\\OutputStageInterface",
        &["MongoDB\\Builder\\Type\\StageInterface"],
    ),
    (
        "MongoDB\\Builder\\Type\\UpdateStageInterface",
        &["MongoDB\\Builder\\Type\\StageInterface"],
    ),
    (
        "MongoDB\\Builder\\Type\\OperatorExpressionInterface",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (Sort::CLASS, &[DICTIONARY_INTERFACE]),
    (TimeUnit::CLASS, &[DICTIONARY_INTERFACE]),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToAny",
        &[
            "MongoDB\\Builder\\Expression\\ResolvesToString",
            "MongoDB\\Builder\\Expression\\ResolvesToObject",
            "MongoDB\\Builder\\Expression\\ResolvesToArray",
            "MongoDB\\Builder\\Expression\\ResolvesToBinData",
            "MongoDB\\Builder\\Expression\\ResolvesToObjectId",
            "MongoDB\\Builder\\Expression\\ResolvesToBool",
            "MongoDB\\Builder\\Expression\\ResolvesToDate",
            "MongoDB\\Builder\\Expression\\ResolvesToNull",
            "MongoDB\\Builder\\Expression\\ResolvesToRegex",
            "MongoDB\\Builder\\Expression\\ResolvesToJavascript",
            "MongoDB\\Builder\\Expression\\ResolvesToTimestamp",
            "MongoDB\\Builder\\Expression\\ResolvesToLong",
            "MongoDB\\Builder\\Expression\\ResolvesToDecimal",
        ],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToArray",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToBinData",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToBool",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToDate",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToDecimal",
        &["MongoDB\\Builder\\Expression\\ResolvesToDouble"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToDouble",
        &["MongoDB\\Builder\\Expression\\ResolvesToNumber"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToInt",
        &["MongoDB\\Builder\\Expression\\ResolvesToNumber"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToJavascript",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToLong",
        &["MongoDB\\Builder\\Expression\\ResolvesToInt"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToNull",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToNumber",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToObject",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToObjectId",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToRegex",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToString",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
    (
        "MongoDB\\Builder\\Expression\\ResolvesToTimestamp",
        &["MongoDB\\Builder\\Type\\ExpressionInterface"],
    ),
];

/// `is_a($class, $parent, true)` among the builder's interfaces.
pub fn is_a(class: &str, parent: &str) -> bool {
    is_a_in(class, parent, &[INTERFACES])
}

/// `$value instanceof $class`, for any class of the builder too.
pub fn instance_of(value: &Value, class: &str) -> bool {
    value
        .as_object()
        .is_some_and(|object| is_instance(&**object, class) || is_a(object.class(), class))
}

/// The full name of a type that the operator tables name shortly.
pub fn full_name(short: &str) -> String {
    let namespace = match short {
        "Binary" | "Decimal128" | "Document" | "Int64" | "Javascript" | "ObjectId"
        | "PackedArray" | "Regex" | "Serializable" | "Timestamp" | "Type" | "UTCDateTime" => {
            "MongoDB\\BSON\\"
        }
        "BSONArray" => "MongoDB\\Model\\",
        "Pipeline" => "MongoDB\\Builder\\",
        "ArrayFieldPath" => "MongoDB\\Builder\\Expression\\",
        _ if short.starts_with("ResolvesTo") => "MongoDB\\Builder\\Expression\\",
        "Optional" | "Sort" | "TimeUnit" => "MongoDB\\Builder\\Type\\",
        _ if short.ends_with("Interface") && short != "DateTimeInterface" => {
            "MongoDB\\Builder\\Type\\"
        }
        _ => "",
    };
    format!("{namespace}{short}")
}

/// `value` as an argument of the union type `types` (short names) in a
/// file with `strict_types`: an int becomes a float where the type has no
/// int; `None` for a value of another type.
pub fn accept(types: &str, value: Value) -> Result<Value, Value> {
    let has = |name: &str| types.split('|').any(|r#type| r#type == name);
    let accepted = match &value {
        Value::Null => has("null"),
        Value::Bool(_) => has("bool"),
        Value::Int(_) if has("int") => true,
        #[expect(clippy::cast_precision_loss, reason = "PHP converts the int this way")]
        Value::Int(int) if has("float") => return Ok(Value::Float(*int as f64)),
        Value::Int(_) | Value::Resource(_) => false,
        Value::Float(_) => has("float"),
        Value::String(_) => has("string"),
        Value::Array(_) => has("array"),
        Value::Object(_) => types
            .split('|')
            .any(|r#type| instance_of(&value, &full_name(r#type))),
    };
    if accepted { Ok(value) } else { Err(value) }
}

/// The `TypeError` for argument `position` of `function`: `name` is `None`
/// for a variadic parameter.
pub fn type_error(
    function: &str,
    position: usize,
    name: Option<&str>,
    types: &str,
    value: &Value,
) -> Thrown {
    let types: Vec<String> = types.split('|').map(full_name).collect();
    let name = name.map_or_else(String::new, |name| format!(" (${name})"));
    Thrown::new(
        "TypeError",
        format!(
            "{function}(): Argument #{position}{name} must be of type {}, {} given",
            types.join("|"),
            value.value_name(),
        ),
        0,
    )
}
