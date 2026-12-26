//! Field paths (`Expression::fieldPath('name')`), as values that the
//! encoder writes as `$name`, and variables (`$$name`).
//!
//! Upstream: mongodb/mongodb src/Builder/Expression/ArrayFieldPath.php src/Builder/Expression/BinDataFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/BoolFieldPath.php src/Builder/Expression/DateFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/DecimalFieldPath.php src/Builder/Expression/DoubleFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/FieldPath.php src/Builder/Expression/IntFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/JavascriptFieldPath.php src/Builder/Expression/LongFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/NullFieldPath.php src/Builder/Expression/NumberFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/ObjectFieldPath.php src/Builder/Expression/ObjectIdFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/RegexFieldPath.php src/Builder/Expression/StringFieldPath.php
//! Upstream: mongodb/mongodb src/Builder/Expression/TimestampFieldPath.php src/Builder/Expression/Variable.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use super::types::{FIELD_PATH_INTERFACE, is_a};
use crate::exception;

/// The class of a variable.
pub const VARIABLE: &str = "MongoDB\\Builder\\Expression\\Variable";

/// A field path of one of the classes
/// `MongoDB\Builder\Expression\*FieldPath`, or a
/// `MongoDB\Builder\Expression\Variable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldPath {
    class: &'static str,
    interface: &'static str,
    name: String,
}

impl FieldPath {
    /// `new $class($name)`: the name must not start with `$`.
    pub(super) fn create(
        class: &'static str,
        interface: &'static str,
        name: &str,
    ) -> Result<Value, Thrown> {
        if name.starts_with('$') {
            return Err(exception::invalid_argument(format!(
                "Name cannot start with a dollar sign: \"{name}\""
            )));
        }
        Ok(Self::unchecked(class, interface, name.to_owned()))
    }

    pub(super) fn unchecked(class: &'static str, interface: &'static str, name: String) -> Value {
        Value::new_object(Self {
            class,
            interface,
            name,
        })
    }

    /// `$path->name`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value is a variable, which is written with `$$`.
    pub(super) fn is_variable(&self) -> bool {
        self.class == VARIABLE
    }
}

impl PhpObject for FieldPath {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        php_array!["name" => self.name.as_str()]
    }

    fn instance_of(&self, class: &str) -> bool {
        is_a(self.interface, class) || (!self.is_variable() && is_a(FIELD_PATH_INTERFACE, class))
    }
}
