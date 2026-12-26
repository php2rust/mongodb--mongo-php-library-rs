//! Upstream: mongodb/mongodb tests/Builder/VariableTest.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{FieldPath, variable};

use crate::support::{INVALID_ARGUMENT, assert_instance_of, expect_exception};

/// The name of a variable.
fn name(variable: &Value) -> &str {
    let object = variable.as_object().expect("an object");
    assert_eq!(object.class(), "MongoDB\\Builder\\Expression\\Variable");
    object
        .downcast_ref::<FieldPath>()
        .expect("a variable")
        .name()
}

#[test]
fn testVariable() -> Result<(), Thrown> {
    let variable = variable::variable("foo")?;
    assert_eq!("foo", name(&variable));
    assert_instance_of("MongoDB\\Builder\\Expression\\ResolvesToAny", &variable);
    Ok(())
}

#[test]
fn testVariableRejectDollarPrefix() {
    expect_exception(variable::variable("$$foo"), INVALID_ARGUMENT);
}

#[test]
fn testSystemVariables() {
    for variable in [
        variable::now(),
        variable::cluster_time(),
        variable::root(),
        variable::current(""),
        variable::remove(),
        variable::descend(),
        variable::prune(),
        variable::keep(),
        variable::search_meta(),
        variable::user_roles(),
    ] {
        assert!(!name(&variable).starts_with("$$"));
    }
}

#[test]
fn testCurrent() {
    assert_eq!(name(&variable::current("")), "CURRENT");
    assert_eq!(name(&variable::current("foo")), "CURRENT.foo");
}

#[test]
fn testCustomVariable() -> Result<(), Thrown> {
    assert_eq!(name(&variable::variable("foo")?), "foo");
    Ok(())
}
