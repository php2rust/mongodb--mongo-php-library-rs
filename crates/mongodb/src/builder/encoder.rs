//! `MongoDB\Builder\BuilderEncoder`: turns the builder's objects into
//! arrays, `stdClass` documents and BSON values.
//!
//! Upstream: mongodb/mongodb src/Builder/BuilderEncoder.php src/Builder/Encoder/CombinedFieldQueryEncoder.php
//! Upstream: mongodb/mongodb src/Builder/Encoder/DateTimeEncoder.php src/Builder/Encoder/DictionaryEncoder.php
//! Upstream: mongodb/mongodb src/Builder/Encoder/FieldPathEncoder.php src/Builder/Encoder/OperatorEncoder.php
//! Upstream: mongodb/mongodb src/Builder/Encoder/OutputWindowEncoder.php src/Builder/Encoder/PipelineEncoder.php
//! Upstream: mongodb/mongodb src/Builder/Encoder/QueryEncoder.php src/Builder/Encoder/RecursiveEncode.php
//! Upstream: mongodb/mongodb src/Builder/Encoder/UpdateEncoder.php src/Builder/Encoder/VariableEncoder.php

use std::fmt;

use php2rs_compatibility_tools::value::iteration::{Keys, foreach};
use php2rs_compatibility_tools::value::object::{StdClass, to_array};
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, PhpString, Thrown, Value,
};
use php2rs_ext_mongodb::bson::UtcDateTime;

use super::field_path::FieldPath;
use super::operator::{Encode, Operator};
use super::pipeline::{Pipeline, UpdatePipeline};
use super::query::{CombinedFieldQuery, QueryObject};
use super::types::{
    DICTIONARY_INTERFACE, FIELD_PATH_INTERFACE, QUERY_INTERFACE, WINDOW_INTERFACE,
    dictionary_value, instance_of, is_undefined,
};
use super::update::Update;
use super::window::OutputWindow;
use crate::codec::Encoder;
use crate::exception;
use crate::functions::is_first_key_operator;

/// `MongoDB\Builder\BuilderEncoder`: turns the builder's objects into arrays,
/// `stdClass` documents and BSON values.
#[derive(Default)]
pub struct BuilderEncoder {
    encoders: Vec<(String, Box<dyn Encoder>)>,
}

impl fmt::Debug for BuilderEncoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let classes: Vec<&str> = self.encoders.iter().map(|(class, _)| &**class).collect();
        f.debug_tuple("BuilderEncoder").field(&classes).finish()
    }
}

/// The default encoders, in the order of the constructor.
#[derive(Clone, Copy)]
enum DefaultEncoder {
    Pipeline,
    Update,
    Variable,
    Dictionary,
    FieldPath,
    CombinedFieldQuery,
    Query,
    OutputWindow,
    Operator,
    DateTime,
}

impl DefaultEncoder {
    /// The encoder for an object of one of the classes that the
    /// constructor names (not the interfaces).
    fn by_class(value: &Object) -> Option<Self> {
        if value.downcast_ref::<Pipeline>().is_some()
            || value.downcast_ref::<UpdatePipeline>().is_some()
        {
            return Some(Self::Pipeline);
        }
        if value.downcast_ref::<Update>().is_some() {
            return Some(Self::Update);
        }
        if let Some(path) = value.downcast_ref::<FieldPath>() {
            return path.is_variable().then_some(Self::Variable);
        }
        if value.downcast_ref::<CombinedFieldQuery>().is_some() {
            return Some(Self::CombinedFieldQuery);
        }
        if value.downcast_ref::<QueryObject>().is_some() {
            return Some(Self::Query);
        }
        value
            .downcast_ref::<OutputWindow>()
            .map(|_| Self::OutputWindow)
    }

    /// The encoder for an object with one of the interfaces.
    fn by_interface(value: &Value, object: &Object) -> Option<Self> {
        if instance_of(value, DICTIONARY_INTERFACE) {
            Some(Self::Dictionary)
        } else if instance_of(value, FIELD_PATH_INTERFACE) {
            Some(Self::FieldPath)
        } else if object.downcast_ref::<Operator>().is_some() {
            Some(Self::Operator)
        } else {
            instance_of(value, "DateTimeInterface").then_some(Self::DateTime)
        }
    }
}

/// The encoder for a value: one given to the constructor, or a default.
enum Selected<'a> {
    Custom(&'a dyn Encoder),
    Default(DefaultEncoder),
}

impl BuilderEncoder {
    /// `new BuilderEncoder()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `new BuilderEncoder($encoders)`: each encoder is used for the
    /// objects of its class or interface, before the default encoders.
    pub fn with_encoders(encoders: impl IntoIterator<Item = (String, Box<dyn Encoder>)>) -> Self {
        Self {
            encoders: encoders.into_iter().collect(),
        }
    }

    /// `getEncoderFor($value)`: an encoder for exactly the class first,
    /// then the first encoder for a parent class or an interface.
    fn encoder_for(&self, value: &Value) -> Option<Selected<'_>> {
        let object = value.as_object()?;
        let custom = |matches: &dyn Fn(&str) -> bool| {
            self.encoders
                .iter()
                .find(|(class, _)| matches(class))
                .map(|(_, encoder)| Selected::Custom(&**encoder))
        };
        custom(&|class| class == object.class())
            .or_else(|| DefaultEncoder::by_class(object).map(Selected::Default))
            .or_else(|| custom(&|class| instance_of(value, class)))
            .or_else(|| DefaultEncoder::by_interface(value, object).map(Selected::Default))
    }

    /// `recursiveEncode($value)`: arrays and `stdClass` objects (these in
    /// place, as PHP does) with their values encoded.
    fn recursive_encode(&self, value: &Value) -> Result<Value, Thrown> {
        if let Value::Array(array) = value {
            let mut encoded = PhpArray::with_capacity(array.len());
            for (key, value) in array {
                encoded.insert(key.clone(), self.recursive_encode(value)?);
            }
            return Ok(Value::Array(encoded));
        }
        if let Value::Object(object) = value
            && let Some(std) = object.downcast_ref::<StdClass>()
            && let Some(store) = object.property_store()
        {
            for (key, value) in &std.properties() {
                store.set_bytes(&key.bytes(), self.recursive_encode(value)?);
            }
            return Ok(value.clone());
        }
        self.encode_if_supported(value)
    }

    fn encode_list(&self, stages: &PhpArray) -> Result<Value, Thrown> {
        let stages: Result<Vec<Value>, Thrown> = stages
            .values()
            .map(|stage| self.recursive_encode(stage))
            .collect();
        Ok(Value::Array(PhpArray::list(stages?)))
    }

    fn encode_update(&self, update: &Update) -> Result<Value, Thrown> {
        let mut encoded = PhpArray::new();
        for operator in update.update().values() {
            let operator = to_array(&self.recursive_encode(operator)?);
            let Some((key, fields)) = operator.first() else {
                continue;
            };
            // The same operator two times: the fields are merged.
            if let Some(store) = encoded
                .get(key)
                .and_then(Value::as_object)
                .and_then(|first| first.property_store())
            {
                for (field, value) in &to_array(fields) {
                    store.set_bytes(&field.bytes(), value.clone());
                }
            } else {
                encoded.insert(key.clone(), fields.clone());
            }
        }
        Ok(Value::Array(encoded))
    }

    fn encode_operator(&self, operator: &Operator) -> Result<Value, Thrown> {
        let result = match operator.encode() {
            Encode::Single => match operator.encoded_properties().next() {
                Some((_, value)) => self.recursive_encode(&value)?,
                None => {
                    return Err(logic(format!(
                        "Class \"{}\" does not have a single property.",
                        operator.class()
                    )));
                }
            },
            Encode::Array => {
                let values: Result<Vec<Value>, Thrown> = operator
                    .encoded_properties()
                    .filter(|(_, value)| !is_undefined(value))
                    .map(|(_, value)| self.recursive_encode(&value))
                    .collect();
                Value::Array(PhpArray::list(values?))
            }
            Encode::Object => {
                let mut result = PhpArray::new();
                for (name, value) in operator.encoded_properties() {
                    if is_undefined(&value) {
                        continue;
                    }
                    let value = self.recursive_encode(&value)?;
                    if let Some(name) = name {
                        result.insert(name, value);
                    } else {
                        for (key, value) in fields(&value)? {
                            result.insert(key, value);
                        }
                    }
                }
                StdClass::object(result)
            }
        };
        let Some(name) = operator.name() else {
            return Ok(result);
        };
        let mut document = PhpArray::new();
        document.insert(name, result);
        Ok(StdClass::object(document))
    }

    fn encode_combined(&self, query: &CombinedFieldQuery) -> Result<Value, Thrown> {
        let mut result = PhpArray::new();
        for filter in query.field_queries().values() {
            let filter = self.recursive_encode(filter)?;
            if !matches!(filter, Value::Array(_) | Value::Object(_)) {
                return Err(logic(format!(
                    "Query filters must an array or an object. Got \"{}\"",
                    filter.debug_type()
                )));
            }
            for (key, value) in &to_array(&filter) {
                result.insert(key.clone(), value.clone());
            }
        }
        Ok(StdClass::object(result))
    }

    fn encode_query(&self, query: &QueryObject) -> Result<Value, Thrown> {
        let mut result = PhpArray::new();
        let mut insert = |key: &Key, value: Value| {
            if result.contains_key(key) {
                return Err(logic(format!(
                    "Duplicate key \"{}\" in query object",
                    String::from_utf8_lossy(&key.bytes())
                )));
            }
            result.insert(key.clone(), value);
            Ok(())
        };
        for (key, value) in query.queries() {
            let encoded = self.recursive_encode(value)?;
            if instance_of(value, QUERY_INTERFACE) {
                for (key, value) in &to_array(&encoded) {
                    insert(key, value.clone())?;
                }
            } else {
                insert(key, encoded)?;
            }
        }
        Ok(StdClass::object(result))
    }

    fn encode_window(&self, window: &OutputWindow) -> Result<Value, Thrown> {
        let result = self.recursive_encode(window.operator())?;
        let mut fields = to_array(&result);
        let is_document = instance_of(&result, StdClass::CLASS);
        if instance_of(window.operator(), WINDOW_INTERFACE) {
            if !is_document {
                return Err(logic(format!(
                    "Expected OutputWindow::$operator to be an stdClass, array or WindowInterface. Got \"{}\"",
                    result.debug_type()
                )));
            }
        } else if !is_first_key_operator(&result)? {
            let first = fields.first().map_or_else(
                || "null".to_owned(),
                |(key, _)| String::from_utf8_lossy(&key.bytes()).into_owned(),
            );
            return Err(logic(format!(
                "Expected OutputWindow::$operator to be an operator. Got \"{first}\""
            )));
        }
        if is_undefined(window.window()) {
            return Ok(if is_document {
                result
            } else {
                StdClass::object(fields)
            });
        }
        fields.insert("window", self.recursive_encode(window.window())?);
        Ok(StdClass::object(fields))
    }

    fn encode_default(
        &self,
        selected: DefaultEncoder,
        value: &Value,
    ) -> Result<Option<Value>, Thrown> {
        let Some(object) = value.as_object() else {
            return Ok(None);
        };
        let encoded = match selected {
            DefaultEncoder::Pipeline => object
                .downcast_ref::<Pipeline>()
                .map(Pipeline::stages)
                .or_else(|| {
                    object
                        .downcast_ref::<UpdatePipeline>()
                        .map(UpdatePipeline::stages)
                })
                .map(|stages| self.encode_list(stages)),
            DefaultEncoder::Update => object
                .downcast_ref::<Update>()
                .map(|update| self.encode_update(update)),
            DefaultEncoder::Variable => Some(Ok(prefixed("$$", object))),
            DefaultEncoder::FieldPath => Some(Ok(prefixed("$", object))),
            DefaultEncoder::Dictionary => dictionary_value(value),
            DefaultEncoder::CombinedFieldQuery => object
                .downcast_ref::<CombinedFieldQuery>()
                .map(|query| self.encode_combined(query)),
            DefaultEncoder::Query => object
                .downcast_ref::<QueryObject>()
                .map(|query| self.encode_query(query)),
            DefaultEncoder::OutputWindow => object
                .downcast_ref::<OutputWindow>()
                .map(|window| self.encode_window(window)),
            DefaultEncoder::Operator => object
                .downcast_ref::<Operator>()
                .map(|operator| self.encode_operator(operator)),
            DefaultEncoder::DateTime => Some(UtcDateTime::new(value).map(Value::new_object)),
        };
        encoded.transpose()
    }
}

/// The entries that `foreach ($value as $key => $field)` gives.
fn fields(value: &Value) -> Result<Vec<(Key, Value)>, Thrown> {
    if let Value::Object(object) = value
        && let Some(entries) = foreach(&**object, Keys::With)
    {
        return entries?
            .map(|entry| {
                let (key, value) = entry?;
                Ok((
                    Key::from_value(&key).unwrap_or_else(|| Key::from("")),
                    value,
                ))
            })
            .collect();
    }
    Ok(to_array(value)
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect())
}

/// `$prefix . $value->name`.
fn prefixed(prefix: &str, path: &Object) -> Value {
    let mut text = prefix.as_bytes().to_vec();
    if let Some(Value::String(name)) = path.property(b"name") {
        text.extend_from_slice(name.as_bytes());
    }
    Value::String(PhpString::from(text))
}

fn logic(message: String) -> Thrown {
    Thrown::new("LogicException", message, 0)
}

impl Encoder for BuilderEncoder {
    fn can_encode(&self, value: &Value) -> bool {
        match self.encoder_for(value) {
            Some(Selected::Custom(encoder)) => encoder.can_encode(value),
            Some(Selected::Default(_)) => true,
            None => false,
        }
    }

    fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        let encoded = match self.encoder_for(value) {
            Some(Selected::Custom(encoder)) if encoder.can_encode(value) => {
                Some(encoder.encode(value)?)
            }
            Some(Selected::Default(encoder)) => self.encode_default(encoder, value)?,
            _ => None,
        };
        encoded.ok_or_else(|| exception::invalid_encodable_value(value))
    }
}
