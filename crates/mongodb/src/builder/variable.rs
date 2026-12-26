//! `MongoDB\Builder\Variable`: the system variables of the aggregation.
//!
//! Upstream: mongodb/mongodb src/Builder/Variable.php

use php2rs_compatibility_tools::value::{Thrown, Value};

use super::expression;
use super::field_path::{FieldPath, VARIABLE};

fn system(name: &str) -> Value {
    FieldPath::unchecked(
        VARIABLE,
        "MongoDB\\Builder\\Expression\\ResolvesToAny",
        name.to_owned(),
    )
}

/// `clusterTime()`: the current timestamp (`CLUSTER_TIME`), only on
/// replica sets and sharded clusters.
pub fn cluster_time() -> Value {
    system("CLUSTER_TIME")
}

/// `current($fieldPath)`: the start of the field path that the stage
/// processes (`CURRENT`), or a field in it; an empty path is `CURRENT`
/// itself.
pub fn current(field_path: &str) -> Value {
    // PHP's `$fieldPath ? ... : ''`: "0" is false too.
    if field_path.is_empty() || field_path == "0" {
        system("CURRENT")
    } else {
        system(&format!("CURRENT.{field_path}"))
    }
}

/// `descend()`: a result of `$redact` that keeps the fields of this level
/// (`DESCEND`).
pub fn descend() -> Value {
    system("DESCEND")
}

/// `keep()`: a result of `$redact` that keeps all fields (`KEEP`).
pub fn keep() -> Value {
    system("KEEP")
}

/// `now()`: the current date (`NOW`).
pub fn now() -> Value {
    system("NOW")
}

/// `prune()`: a result of `$redact` that excludes all fields (`PRUNE`).
pub fn prune() -> Value {
    system("PRUNE")
}

/// `remove()`: the missing value (`REMOVE`), to exclude a field.
pub fn remove() -> Value {
    system("REMOVE")
}

/// `root()`: the root document (`ROOT`).
pub fn root() -> Value {
    system("ROOT")
}

/// `searchMeta()`: the metadata of an Atlas Search query (`SEARCH_META`).
pub fn search_meta() -> Value {
    system("SEARCH_META")
}

/// `userRoles()`: the roles of the current user (`USER_ROLES`).
pub fn user_roles() -> Value {
    system("USER_ROLES")
}

/// `variable($name)`: a variable of the user.
pub fn variable(name: &str) -> Result<Value, Thrown> {
    expression::variable(name)
}
