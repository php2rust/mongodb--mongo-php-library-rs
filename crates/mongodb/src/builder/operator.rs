//! The operator classes of the builder, all as one Rust type that reads
//! its class from a table ([`Definition`]).
//!
//! Upstream: mongodb/mongodb src/Builder/Type/Encode.php

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_ext_mongodb::bson::Javascript;

use super::operators::{accumulator, expression, query, search, stage, update};
use super::query::QueryObject;
use super::types::{Optional, accept, full_name, is_a, type_error};
use crate::exception;

/// An argument for one parameter of a factory function.
pub trait Argument: Into<Value> {}

impl<T: Into<Value>> Argument for T {}

/// The arguments for a variadic parameter of a factory function: integer
/// keys for positional arguments, names for named arguments.
pub trait Arguments: Into<PhpArray> {}

impl<T: Into<PhpArray>> Arguments for T {}

/// `MongoDB\Builder\Type\Encode`: how the encoder writes an operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encode {
    /// The list of the property values.
    Array,
    /// A document of the properties.
    Object,
    /// The value of the only property.
    Single,
}

/// What a constructor does with an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    /// The default is `Optional::Undefined`.
    Optional,
    /// The default is `[]`.
    DefaultEmpty,
    /// The default is `'js'`.
    DefaultJs,
    /// The default is `true`.
    DefaultTrue,
    /// A string must start with `$`.
    Expression,
    /// An array must be a list.
    List,
    /// A countable value must have two items.
    Pair,
    /// A string becomes a `MongoDB\BSON\Javascript`.
    Code,
    /// An array becomes a `QueryObject`.
    Query,
    /// Variadic: at least one argument.
    NotEmpty,
    /// Variadic: no named arguments.
    Positional,
    /// Variadic: only named arguments, kept as a `stdClass`.
    Named,
}

/// A constructor's parameter.
#[derive(Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: &'static str,
    /// The union type, with short class names.
    pub types: &'static str,
    pub checks: &'static [Check],
}

impl Parameter {
    /// `Arguments` parameters have one of these checks.
    fn is_variadic(&self) -> bool {
        self.checks
            .iter()
            .any(|check| matches!(check, Check::Positional | Check::Named))
    }

    fn default(&self) -> Option<Value> {
        self.checks.iter().find_map(|check| match check {
            Check::Optional => Some(Optional::Undefined.into()),
            Check::DefaultEmpty => Some(Value::Array(PhpArray::new())),
            Check::DefaultJs => Some("js".into()),
            Check::DefaultTrue => Some(Value::Bool(true)),
            _ => None,
        })
    }

    /// The constructor's statements for this parameter.
    fn check(&self, mut value: Value) -> Result<Value, Thrown> {
        let name = self.name;
        for check in self.checks {
            match (check, &value) {
                (Check::Expression, Value::String(text)) if !text.as_bytes().starts_with(b"$") => {
                    return Err(exception::invalid_argument(format!(
                        "Argument ${name} can be an expression, field paths and variable names must be prefixed by \"$\" or \"$$\"."
                    )));
                }
                (Check::List, Value::Array(array)) if !array.is_list() => {
                    return Err(exception::invalid_argument(format!(
                        "Expected ${name} argument to be a list, got an associative array."
                    )));
                }
                (Check::Pair, _) => {
                    if let Some(count) = count(&value)?
                        && count != 2
                    {
                        return Err(exception::invalid_argument(format!(
                            "Expected exactly 2 items for ${name}, got {count}."
                        )));
                    }
                }
                (Check::Code, Value::String(code)) => {
                    value = Javascript::new(code.as_bytes(), None)?.object();
                }
                (Check::Query, Value::Array(queries)) => value = QueryObject::create(queries)?,
                (Check::NotEmpty, Value::Array(array)) if array.is_empty() => {
                    return Err(exception::invalid_argument(format!(
                        "Expected at least 1 values for ${name}, got 0."
                    )));
                }
                (Check::Positional, Value::Array(array)) if !array.is_list() => {
                    return Err(exception::invalid_argument(format!(
                        "Expected ${name} arguments to be a list (array), named arguments are not supported"
                    )));
                }
                (Check::Named, Value::Array(array)) => {
                    if array.keys().any(|key| key.as_str().is_none()) {
                        return Err(exception::invalid_argument(format!(
                            "Expected ${name} arguments to be a map (object), named arguments (<name>:<value>) or array unpacking ...['<name>' => <value>] must be used"
                        )));
                    }
                    value = StdClass::object(array.clone());
                }
                _ => {}
            }
        }
        Ok(value)
    }
}

/// `count($value)`, or `None` for a value that is not countable.
fn count(value: &Value) -> Result<Option<i64>, Thrown> {
    Ok(match value {
        Value::Array(array) => i64::try_from(array.len()).ok(),
        Value::Object(object) if object.instance_of("Countable") => {
            match object.call_method("count", &[]).transpose()? {
                Some(Value::Int(count)) => Some(count),
                _ => None,
            }
        }
        _ => None,
    })
}

/// An operator class.
#[derive(Debug, PartialEq, Eq)]
pub struct Definition {
    /// The factory's class and method.
    pub factory: &'static str,
    pub function: &'static str,
    pub class: &'static str,
    /// The interfaces, with their short names.
    pub interfaces: &'static [&'static str],
    /// `ENCODE`.
    pub encode: Encode,
    /// `NAME`.
    pub name: Option<&'static str>,
    /// `PROPERTIES`: each property with its key in the document, or `None`
    /// for a property whose fields are merged into the document.
    pub properties: &'static [(&'static str, Option<&'static str>)],
    pub parameters: &'static [Parameter],
}

impl Definition {
    /// The operator, from one value for each parameter (an array for a
    /// variadic parameter), or the exception for a missing argument.
    pub fn build(
        &'static self,
        function: &str,
        arguments: impl IntoIterator<Item = Result<Value, Thrown>>,
    ) -> Result<Value, Thrown> {
        let mut accepted = Vec::with_capacity(self.parameters.len());
        for (index, (parameter, value)) in self.parameters.iter().zip(arguments).enumerate() {
            let value = match value? {
                Value::Array(array) if parameter.is_variadic() => {
                    let mut values = PhpArray::with_capacity(array.len());
                    let mut position = index;
                    for (key, value) in &array {
                        // PHP reports the same number for all named arguments.
                        let number = position + 1;
                        position += usize::from(key.as_str().is_none());
                        let value = accept(parameter.types, value.clone()).map_err(|value| {
                            type_error(function, number, None, parameter.types, &value)
                        })?;
                        values.insert(key.clone(), value);
                    }
                    Value::Array(values)
                }
                value => accept(parameter.types, value).map_err(|value| {
                    type_error(
                        function,
                        index + 1,
                        Some(parameter.name),
                        parameter.types,
                        &value,
                    )
                })?,
            };
            accepted.push(value);
        }
        let mut properties = PhpArray::with_capacity(accepted.len());
        for (parameter, value) in self.parameters.iter().zip(accepted) {
            properties.insert(parameter.name, parameter.check(value)?);
        }
        Ok(Value::new_object(Operator {
            definition: self,
            properties,
        }))
    }

    /// [`Definition::build`] for the factory function.
    pub fn call(
        &'static self,
        arguments: impl IntoIterator<Item = Value>,
    ) -> Result<Value, Thrown> {
        self.build(
            &format!("{}::{}", self.factory, self.function),
            arguments.into_iter().map(Ok),
        )
    }

    /// One value for each parameter, from positional and named arguments;
    /// a missing argument is an exception only when the function receives
    /// it, after the checks of the arguments before it.
    fn bind(
        &self,
        function: &str,
        arguments: &PhpArray,
    ) -> Result<Vec<Result<Value, Thrown>>, Thrown> {
        let mut values: Vec<Option<Value>> = vec![None; self.parameters.len()];
        let mut rest = PhpArray::new();
        let variadic = self.parameters.iter().any(Parameter::is_variadic);
        let fixed = self.parameters.len() - usize::from(variadic);
        let mut position = 0;
        for (key, value) in arguments {
            let Some(name) = key.as_str() else {
                if position < fixed {
                    values[position] = Some(value.clone());
                } else if variadic && rest.push(value.clone()).is_err() {
                    break;
                }
                position += 1;
                continue;
            };
            let parameter = self.parameters[..fixed]
                .iter()
                .position(|parameter| parameter.name.as_bytes() == name.as_bytes());
            match parameter {
                Some(index) if values[index].is_some() => {
                    return Err(Thrown::new(
                        "Error",
                        format!(
                            "Named parameter ${} overwrites previous argument",
                            self.parameters[index].name
                        ),
                        0,
                    ));
                }
                Some(index) => values[index] = Some(value.clone()),
                None if variadic => rest.insert(key.clone(), value.clone()),
                None => {
                    return Err(Thrown::new(
                        "Error",
                        format!("Unknown named parameter ${}", name.to_string_lossy()),
                        0,
                    ));
                }
            }
        }
        let given = values
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |last| last + 1);
        let required = self.parameters[..fixed]
            .iter()
            .filter(|parameter| parameter.default().is_none())
            .count();
        let quantity = if required < fixed {
            "at least"
        } else {
            "exactly"
        };
        let missing = |message: String| Thrown::new("ArgumentCountError", message, 0);
        self.parameters
            .iter()
            .zip(values)
            .enumerate()
            .map(|(index, (parameter, value))| {
                if parameter.is_variadic() {
                    return Ok(Ok(Value::Array(rest.clone())));
                }
                if let Some(value) = value.or_else(|| parameter.default()) {
                    return Ok(Ok(value));
                }
                // An argument between the given ones: the call fails first.
                if given > index {
                    return Err(missing(format!(
                        "{function}(): Argument #{} (${}) not passed",
                        index + 1,
                        parameter.name
                    )));
                }
                Ok(Err(missing(format!(
                    "Too few arguments to function {function}(), {given} passed and {quantity} {required} expected"
                ))))
            })
            .collect()
    }
}

/// An operator of the builder: an object of one of the classes
/// `MongoDB\Builder\{Accumulator,Expression,Query,Search,Stage,Update}\*`.
#[derive(Debug, Clone, PartialEq)]
pub struct Operator {
    definition: &'static Definition,
    properties: PhpArray,
}

impl Operator {
    /// `new $class(...$arguments)` for an operator class, with positional
    /// and named arguments; `None` for a class that is not an operator.
    pub fn construct(class: &str, arguments: &PhpArray) -> Option<Result<Value, Thrown>> {
        let class = class.trim_start_matches('\\');
        let definition = [
            accumulator::DEFINITIONS,
            expression::DEFINITIONS,
            query::DEFINITIONS,
            search::DEFINITIONS,
            stage::DEFINITIONS,
            update::DEFINITIONS,
        ]
        .into_iter()
        .flatten()
        .find(|definition| definition.class.eq_ignore_ascii_case(class))?;
        let function = format!("{}::__construct", definition.class);
        Some(
            definition
                .bind(&function, arguments)
                .and_then(|values| definition.build(&function, values)),
        )
    }

    /// `static::NAME`.
    pub const fn name(&self) -> Option<&'static str> {
        self.definition.name
    }

    /// `static::ENCODE`.
    pub(super) const fn encode(&self) -> Encode {
        self.definition.encode
    }

    /// `foreach (static::PROPERTIES as $property => $name)`, with the
    /// property's value.
    pub(super) fn encoded_properties(
        &self,
    ) -> impl Iterator<Item = (Option<&'static str>, Value)> + '_ {
        self.definition
            .properties
            .iter()
            .map(|(property, name)| (*name, self.get(property)))
    }

    /// `$operator->$property`; `null` for an unknown property.
    pub fn get(&self, property: &str) -> Value {
        self.properties
            .get(&Key::from(property))
            .cloned()
            .unwrap_or_default()
    }
}

impl PhpObject for Operator {
    fn class(&self) -> &str {
        self.definition.class
    }

    fn properties(&self) -> PhpArray {
        self.properties.clone()
    }

    fn instance_of(&self, class: &str) -> bool {
        self.definition
            .interfaces
            .iter()
            .any(|interface| is_a(&full_name(interface), class))
    }
}

/// Defines the factory functions of a class with `FactoryTrait`, one for
/// each operator, and `DEFINITIONS`, their operator classes.
macro_rules! operators {
    ($factory:literal; $(
        $(#[$doc:meta])*
        $function:ident $method:literal = $class:literal [$($interface:literal),*] $encode:ident $name:tt
        {$($property:literal => $key:expr),*}
        ($($parameter:ident: $kind:ident $php_name:literal $types:literal [$($check:ident),*]),* $(,)?);
    )*) => {
        /// The operator classes.
        pub static DEFINITIONS: &[&$crate::builder::operator::Definition] =
            &[$(&definitions::$function),*];

        #[allow(
            non_upper_case_globals,
            clippy::wildcard_imports,
            reason = "each static has the name of its factory function"
        )]
        mod definitions {
            use $crate::builder::operator::{Check, Definition, Encode, Parameter};

            $(pub static $function: Definition = Definition {
                factory: $factory,
                function: $method,
                class: concat!($factory, "\\", $class),
                interfaces: &[$($interface),*],
                encode: Encode::$encode,
                name: $name,
                properties: &[$(($property, $key)),*],
                parameters: &[$(Parameter {
                    name: $php_name,
                    types: $types,
                    checks: &[$(Check::$check),*],
                }),*],
            };)*
        }

        $(
            $(#[$doc])*
            #[allow(
                clippy::too_many_arguments,
                clippy::doc_markdown,
                clippy::too_long_first_doc_paragraph,
                reason = "the parameters and the text of the PHP method"
            )]
            pub fn $function(
                $($parameter: impl $crate::builder::operator::$kind),*
            ) -> Result<
                php2rs_compatibility_tools::value::Value,
                php2rs_compatibility_tools::value::Thrown,
            > {
                definitions::$function.call([
                    $($crate::builder::operator::argument!($kind $parameter)),*
                ])
            }
        )*
    };
}

/// One argument of a factory function as a value.
macro_rules! argument {
    (Argument $parameter:ident) => {
        $parameter.into()
    };
    (Arguments $parameter:ident) => {
        php2rs_compatibility_tools::value::Value::Array($parameter.into())
    };
}

/// Defines the methods of [`super::FluentPipelineFactory`].
macro_rules! fluent {
    ($(
        $(#[$doc:meta])*
        $function:ident($($parameter:ident: $kind:ident),*);
    )*) => {
        impl $crate::builder::FluentPipelineFactory {
            $(
                $(#[$doc])*
                #[allow(
                    clippy::too_many_arguments,
                    clippy::doc_markdown,
                    clippy::too_long_first_doc_paragraph,
                clippy::too_long_first_doc_paragraph,
                    reason = "the parameters and the text of the PHP method"
                )]
                pub fn $function(
                    self,
                    $($parameter: impl $crate::builder::operator::$kind),*
                ) -> Result<Self, php2rs_compatibility_tools::value::Thrown> {
                    Ok(self.stage($crate::builder::operators::stage::$function($($parameter),*)?))
                }
            )*
        }
    };
}

pub(crate) use argument;
pub(crate) use fluent;
pub(crate) use operators;
