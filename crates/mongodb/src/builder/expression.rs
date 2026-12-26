//! `MongoDB\Builder\Expression`: the factory of the aggregation
//! expressions.
//!
//! Upstream: mongodb/mongodb src/Builder/Expression.php src/Builder/Expression/ExpressionFactoryTrait.php

use php2rs_compatibility_tools::value::{Thrown, Value};

use super::field_path::{FieldPath, VARIABLE};
pub use super::operators::expression::*;

/// Defines the functions that make field paths.
macro_rules! field_paths {
    ($($(#[$doc:meta])* $function:ident = $class:literal, $interface:literal;)*) => {
        $(
            $(#[$doc])*
            pub fn $function(name: &str) -> Result<Value, Thrown> {
                FieldPath::create(
                    concat!("MongoDB\\Builder\\Expression\\", $class),
                    concat!("MongoDB\\Builder\\Expression\\", $interface),
                    name,
                )
            }
        )*
    };
}

field_paths! {
    /// `arrayFieldPath($name)`: the path of a field of the type `array`.
    array_field_path = "ArrayFieldPath", "ResolvesToArray";
    /// `binDataFieldPath($name)`: the path of a field of the type `binData`.
    bin_data_field_path = "BinDataFieldPath", "ResolvesToBinData";
    /// `boolFieldPath($name)`: the path of a field of the type `bool`.
    bool_field_path = "BoolFieldPath", "ResolvesToBool";
    /// `dateFieldPath($name)`: the path of a field of the type `date`.
    date_field_path = "DateFieldPath", "ResolvesToDate";
    /// `decimalFieldPath($name)`: the path of a field of the type `decimal`.
    decimal_field_path = "DecimalFieldPath", "ResolvesToDecimal";
    /// `doubleFieldPath($name)`: the path of a field of the type `double`.
    double_field_path = "DoubleFieldPath", "ResolvesToDouble";
    /// `fieldPath($name)`: a field path of any type.
    field_path = "FieldPath", "ResolvesToAny";
    /// `intFieldPath($name)`: the path of a field of the type `int`.
    int_field_path = "IntFieldPath", "ResolvesToInt";
    /// `javascriptFieldPath($name)`: the path of a field of the type `javascript`.
    javascript_field_path = "JavascriptFieldPath", "ResolvesToJavascript";
    /// `longFieldPath($name)`: the path of a field of the type `long`.
    long_field_path = "LongFieldPath", "ResolvesToLong";
    /// `nullFieldPath($name)`: the path of a field of the type `null`.
    null_field_path = "NullFieldPath", "ResolvesToNull";
    /// `numberFieldPath($name)`: the path of a field of the type `number`.
    number_field_path = "NumberFieldPath", "ResolvesToNumber";
    /// `objectFieldPath($name)`: the path of a field of the type `object`.
    object_field_path = "ObjectFieldPath", "ResolvesToObject";
    /// `objectIdFieldPath($name)`: the path of a field of the type `objectId`.
    object_id_field_path = "ObjectIdFieldPath", "ResolvesToObjectId";
    /// `regexFieldPath($name)`: the path of a field of the type `regex`.
    regex_field_path = "RegexFieldPath", "ResolvesToRegex";
    /// `stringFieldPath($name)`: the path of a field of the type `string`.
    string_field_path = "StringFieldPath", "ResolvesToString";
    /// `timestampFieldPath($name)`: the path of a field of the type `timestamp`.
    timestamp_field_path = "TimestampFieldPath", "ResolvesToTimestamp";
}

/// `variable($name)`: the variable `$$name`.
pub fn variable(name: &str) -> Result<Value, Thrown> {
    FieldPath::create(
        VARIABLE,
        "MongoDB\\Builder\\Expression\\ResolvesToAny",
        name,
    )
}
