//! Upstream: mongodb/mongodb tests/Builder/VariableTest.php

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{FieldPath, variable};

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
