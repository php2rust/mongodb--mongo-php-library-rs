//! `MongoDB\Builder\Update`: the factory of the update operators, and the
//! object that combines them.
//!
//! Upstream: mongodb/mongodb src/Builder/Update.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

pub use super::operators::update::*;
use super::types::{accept, type_error};

const FIELD: &str = "FieldPathInterface|string";
const UPDATE: &str = "UpdateInterface";

/// `unset(...$field)`: removes fields, given as names or field paths.
///
/// <https://www.mongodb.com/docs/manual/reference/operator/update/unset/>
pub fn unset(field: impl Into<PhpArray>) -> Result<Value, Thrown> {
    let mut fields = PhpArray::new();
    for (index, value) in field.into().values().enumerate() {
        let value = accept(FIELD, value.clone()).map_err(|value| {
            type_error(
                "MongoDB\\Builder\\Update::unset",
                index + 1,
                None,
                FIELD,
                &value,
            )
        })?;
        let name = match &value {
            Value::Object(path) => path.property(b"name").unwrap_or_default(),
            name => name.clone(),
        };
        if let Value::String(name) = name {
            fields.insert(name, "".into());
        }
    }
    generated_unset(fields)
}

/// `MongoDB\Builder\Update`: update operators, combined.
#[derive(Debug, Clone, PartialEq)]
pub struct Update {
    update: PhpArray,
}

impl Update {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\Builder\\Update";

    /// `new Update(...$update)`.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the object is a PHP value, as the operators are"
    )]
    pub fn new(update: impl Into<PhpArray>) -> Result<Value, Thrown> {
        let update = update.into();
        for (index, value) in update.values().enumerate() {
            accept(UPDATE, value.clone()).map_err(|value| {
                type_error(
                    "MongoDB\\Builder\\Update::__construct",
                    index + 1,
                    None,
                    UPDATE,
                    &value,
                )
            })?;
        }
        Ok(Value::new_object(Self { update }))
    }

    /// `$update`.
    pub const fn update(&self) -> &PhpArray {
        &self.update
    }
}

impl PhpObject for Update {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        php_array!["update" => self.update.clone()]
    }
}
