//! `MongoDB\Builder\Type\OutputWindow`: a window operator with its window.
//!
//! Upstream: mongodb/mongodb src/Builder/Type/OutputWindow.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use super::operator::Argument;
use super::types::{Optional, WINDOW_INTERFACE, accept, is_a, is_undefined, type_error};
use crate::exception;

/// The parameters of the constructor.
const PARAMETERS: [(&str, &str); 4] = [
    (
        "operator",
        "Document|Serializable|WindowInterface|stdClass|array",
    ),
    ("documents", "Optional|array"),
    ("range", "Optional|array"),
    ("unit", "Optional|TimeUnit|string"),
];

/// `MongoDB\Builder\Type\OutputWindow`: a window operator with its window.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputWindow {
    operator: Value,
    window: Value,
}

impl OutputWindow {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Type\\OutputWindow";

    /// `new OutputWindow($operator, $documents, $range, $unit)`.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the object is a PHP value, as the operators are"
    )]
    pub fn new(
        operator: impl Argument,
        documents: impl Argument,
        range: impl Argument,
        unit: impl Argument,
    ) -> Result<Value, Thrown> {
        Self::create(
            "MongoDB\\Builder\\Type\\OutputWindow::__construct",
            [operator.into(), documents.into(), range.into(), unit.into()],
        )
    }

    pub(super) fn create(function: &str, arguments: [Value; 4]) -> Result<Value, Thrown> {
        for (index, (value, (name, types))) in arguments.iter().zip(PARAMETERS).enumerate() {
            accept(types, value.clone())
                .map_err(|value| type_error(function, index + 1, Some(name), types, &value))?;
        }
        let [operator, documents, range, unit] = arguments;
        let mut window = PhpArray::new();
        if let Value::Array(documents) = documents {
            check_pair(&documents, "documents", "string or int", |value| {
                matches!(value, Value::String(_) | Value::Int(_))
            })?;
            window.insert("documents", Value::Array(documents));
        }
        if let Value::Array(range) = range {
            check_pair(&range, "range", "string or numeric", is_string_or_numeric)?;
            window.insert("range", Value::Array(range));
        }
        if !is_undefined(&unit) {
            window.insert("unit", unit);
        }
        Ok(Value::new_object(Self {
            operator,
            window: if window.is_empty() {
                Optional::Undefined.into()
            } else {
                StdClass::object(window)
            },
        }))
    }

    /// `$operator`.
    pub const fn operator(&self) -> &Value {
        &self.operator
    }

    /// `$window`: a `stdClass`, or `Optional::Undefined`.
    pub const fn window(&self) -> &Value {
        &self.window
    }
}

/// `is_string($value) || is_numeric($value)`.
const fn is_string_or_numeric(value: &Value) -> bool {
    matches!(value, Value::Int(_) | Value::Float(_) | Value::String(_))
}

/// The argument must be a list of two values that `is_valid` accepts.
fn check_pair(
    values: &PhpArray,
    name: &str,
    expected: &str,
    is_valid: impl Fn(&Value) -> bool,
) -> Result<(), Thrown> {
    let pair: Vec<&Value> = values.values().collect();
    let ([first, second], true) = (pair.as_slice(), values.is_list()) else {
        return Err(exception::invalid_argument(format!(
            "Expected ${name} argument to be a list of 2 {expected}"
        )));
    };
    if is_valid(first) && is_valid(second) {
        return Ok(());
    }
    Err(exception::invalid_argument(format!(
        "Expected ${name} argument to be a list of 2 {expected}. Got [{}, {}]",
        first.debug_type(),
        second.debug_type()
    )))
}

impl PhpObject for OutputWindow {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        php_array!["operator" => self.operator.clone(), "window" => self.window.clone()]
    }

    fn instance_of(&self, class: &str) -> bool {
        is_a(WINDOW_INTERFACE, class)
    }
}
