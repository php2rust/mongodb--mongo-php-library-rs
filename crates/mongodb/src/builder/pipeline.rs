//! `MongoDB\Builder\Pipeline` and `UpdatePipeline`: a list of stages.
//!
//! Upstream: mongodb/mongodb src/Builder/Pipeline.php src/Builder/UpdatePipeline.php

use php2rs_compatibility_tools::value::object::ArrayIterator;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use super::types::{accept, instance_of, type_error};
use crate::exception;

/// The stages of the arguments: a list and a pipeline of the same class
/// give their stages, any other value is a stage.
fn stages(
    class: &str,
    types: &str,
    arguments: &PhpArray,
    nested: impl Fn(&Value) -> Option<PhpArray>,
) -> Result<PhpArray, Thrown> {
    let mut stages = Vec::with_capacity(arguments.len());
    for (index, value) in arguments.values().enumerate() {
        // The factory table's types do not name this class.
        if !instance_of(value, class) {
            accept(types, value.clone()).map_err(|value| {
                let mut error = type_error(
                    &format!("{class}::__construct"),
                    index + 1,
                    None,
                    types,
                    &value,
                );
                error.message = error
                    .message
                    .to_string_lossy()
                    .replacen("Interface|", &format!("Interface|{class}|"), 1)
                    .into();
                error
            })?;
        }
    }
    if !arguments.is_list() {
        return Err(exception::invalid_argument(
            "Named arguments are not supported for pipelines",
        ));
    }
    for value in arguments.values() {
        match value {
            Value::Array(list) if list.is_list() => stages.extend(list.values().cloned()),
            value => match nested(value) {
                Some(list) => stages.extend(list.values().cloned()),
                None => stages.push(value.clone()),
            },
        }
    }
    Ok(PhpArray::list(stages))
}

macro_rules! pipeline {
    ($(#[$doc:meta])* $type:ident, $class:literal, $types:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $type {
            stages: PhpArray,
        }

        impl $type {
            /// The class name.
            pub const CLASS: &'static str = $class;

            /// The constructor: each argument is a stage, a list of stages
            /// or a pipeline.
            #[expect(
                clippy::new_ret_no_self,
                reason = "the object is a PHP value, as the stages are"
            )]
            pub fn new(stages_or_pipelines: &PhpArray) -> Result<Value, Thrown> {
                let stages = stages($class, $types, stages_or_pipelines, |value| {
                    let pipeline = value.as_object()?.downcast_ref::<Self>()?;
                    Some(pipeline.stages.clone())
                })?;
                Ok(Value::new_object(Self { stages }))
            }

            /// The stages, as `getIterator()` gives them.
            pub const fn stages(&self) -> &PhpArray {
                &self.stages
            }
        }

        impl PhpObject for $type {
            fn class(&self) -> &str {
                Self::CLASS
            }

            // `$stages` is private.
            fn properties(&self) -> PhpArray {
                PhpArray::new()
            }

            fn instance_of(&self, class: &str) -> bool {
                class.eq_ignore_ascii_case("IteratorAggregate")
                    || class.eq_ignore_ascii_case("Traversable")
            }

            fn call_method(
                &self,
                name: &str,
                _arguments: &[Value],
            ) -> Option<Result<Value, Thrown>> {
                name.eq_ignore_ascii_case("getIterator")
                    .then(|| Ok(Value::new_object(ArrayIterator::new(self.stages.clone()))))
            }
        }
    };
}

pipeline! {
    /// `MongoDB\Builder\Pipeline`: an aggregation pipeline.
    Pipeline, "MongoDB\\Builder\\Pipeline", "StageInterface|stdClass|array"
}

pipeline! {
    /// `MongoDB\Builder\UpdatePipeline`: the pipeline of an update.
    UpdatePipeline, "MongoDB\\Builder\\UpdatePipeline", "UpdateStageInterface|stdClass|array"
}
