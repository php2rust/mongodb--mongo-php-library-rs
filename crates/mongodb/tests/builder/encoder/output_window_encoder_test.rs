//! Upstream: mongodb/mongodb tests/Builder/Encoder/OutputWindowEncoderTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{BuilderEncoder, Optional, accumulator, instance_of};
use php2rs_mongodb_mongodb::codec::Encoder;

use crate::builder::support::object;

#[test]
fn testSharedOperatorIsNotModified() -> Result<(), Thrown> {
    let operator = object(php_array!["$sum" => "$x"]);
    let encoder = BuilderEncoder::new();
    let encode = |from: i64, to: i64| {
        encoder.encode(&accumulator::output_window(
            operator.clone(),
            php_array![from, to],
            Optional::Undefined,
            Optional::Undefined,
        )?)
    };
    let expected = |from: i64, to: i64| -> Value {
        object(php_array![
            "$sum" => "$x",
            "window" => object(php_array!["documents" => php_array![from, to]]),
        ])
    };

    let first = encode(-1, 0)?;
    let second = encode(0, 1)?;

    assert!(loose_equals(&first, &expected(-1, 0)));
    assert!(loose_equals(&second, &expected(0, 1)));
    assert!(loose_equals(&operator, &object(php_array!["$sum" => "$x"])));
    assert!(instance_of(&first, "stdClass"));
    Ok(())
}
