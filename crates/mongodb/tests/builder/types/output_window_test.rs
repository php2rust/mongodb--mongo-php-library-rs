//! Upstream: mongodb/mongodb tests/Builder/Type/OutputWindowTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Optional, OutputWindow, TimeUnit};

use crate::builder::support::{assert_invalid_argument, object, stub};

const WINDOW: &str = "MongoDB\\Builder\\Type\\WindowInterface";

fn assert_window(result: Result<Value, Thrown>, operator: &Value, window: &Value) {
    let value = result.expect("a window");
    let output = value
        .as_object()
        .and_then(|object| object.downcast_ref::<OutputWindow>())
        .expect("a window");
    assert_eq!(output.operator(), operator);
    assert!(loose_equals(output.window(), window), "{output:?}");
}

#[test]
fn testWithoutWindowOptions() {
    let operator = stub(WINDOW);
    let undefined = Optional::Undefined;
    assert_window(
        OutputWindow::new(operator.clone(), undefined, undefined, undefined),
        &operator,
        &undefined.into(),
    );
}

#[test]
fn testWithDocuments() {
    let operator = stub(WINDOW);
    assert_window(
        OutputWindow::new(
            operator.clone(),
            php_array![1, 5],
            Optional::Undefined,
            Optional::Undefined,
        ),
        &operator,
        &object(php_array!["documents" => php_array![1, 5]]),
    );
}

#[test]
fn testWithRange() {
    let operator = stub(WINDOW);
    assert_window(
        OutputWindow::new(
            operator.clone(),
            Optional::Undefined,
            php_array![1.2, 5.8],
            Optional::Undefined,
        ),
        &operator,
        &object(php_array!["range" => php_array![1.2, 5.8]]),
    );
}

#[test]
fn testWithUnit() {
    let operator = stub(WINDOW);
    assert_window(
        OutputWindow::new(
            operator.clone(),
            Optional::Undefined,
            Optional::Undefined,
            TimeUnit::Day,
        ),
        &operator,
        &object(php_array!["unit" => TimeUnit::Day]),
    );
}

#[test]
fn testRejectInvalidDocuments() {
    for documents in [
        php_array![1],
        php_array![1, 2, 3],
        php_array![1, true],
        php_array![1, 4.3],
        php_array!["foo" => 1, "bar" => 2],
    ] {
        assert_invalid_argument(
            OutputWindow::new(
                stub(WINDOW),
                documents,
                Optional::Undefined,
                Optional::Undefined,
            ),
            "Expected $documents argument to be a list of 2 string or int",
        );
    }
}

#[test]
fn testRejectInvalidRange() {
    for range in [
        php_array![1],
        php_array![1, 2, 3],
        php_array![1, true],
        php_array!["foo" => 1, "bar" => 2],
    ] {
        assert_invalid_argument(
            OutputWindow::new(
                stub(WINDOW),
                Optional::Undefined,
                range,
                Optional::Undefined,
            ),
            "Expected $range argument to be a list of 2 string or numeric",
        );
    }
}
