//! The servers that a test needs: `MongoDB\Tests\UnifiedSpecTests\RunOnRequirement`
//! and `ServerParameterHelper`.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/RunOnRequirement.php tests/UnifiedSpecTests/ServerParameterHelper.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::Client;

use crate::context::first_reply;
use crate::matches::{ExtraRootKeys, Matches, Operators};
use crate::util::{
    Checked, Stop, boolean, check, fail, field, has_only_keys, list, object, optional, string,
    string_key, strings,
};

const TOPOLOGIES: [&str; 5] = [
    "single",
    "replicaset",
    "sharded",
    "sharded-replicaset",
    "load-balanced",
];

/// What the test server is.
#[derive(Debug)]
pub struct TestServer {
    version: String,
    topology: &'static str,
    is_authenticated: bool,
    parameters: PhpArray,
}

/// The numbers of a version, which compare as `version_compare()` does.
pub fn version(text: &str) -> Checked<Vec<u64>> {
    let parts: Result<Vec<u64>, _> = text.split('.').map(str::parse).collect();
    parts.or_else(|_| fail(format!("{text} is not a version")))
}

impl TestServer {
    /// Asks the server of `client`.
    pub fn new(client: &Client) -> Checked<Self> {
        let build = first_reply(client, "admin", php_array!["buildInfo" => 1])?;
        let version = optional(&build, "version", string)?.unwrap_or_default();
        // Without a suffix such as `-rc1`.
        let version = version.split(['-', '+']).next().unwrap_or_default();
        let server = client.manager().select_server(None)?;
        let topology = match server.server_type() {
            1 => "single",
            2 => "sharded-replicaset",
            4 => "replicaset",
            13 => "load-balanced",
            other => return fail(format!("Topology of the server type {other}")),
        };
        let status = first_reply(client, "admin", php_array!["connectionStatus" => 1])?;
        let status = optional(&status, "authInfo", |info| Ok(to_array(info)))?;
        let users = status.and_then(|info| field(&info, "authenticatedUsers"));
        Ok(Self {
            version: version.to_owned(),
            topology,
            is_authenticated: users.is_some_and(|users| !to_array(&users).is_empty()),
            parameters: first_reply(client, "admin", php_array!["getParameter" => "*"])?,
        })
    }

    /// `checkRunOnRequirements($runOnRequirements)`: skips the test when
    /// the server has none of the requirements.
    pub fn check(&self, requirements: &Value) -> Checked {
        let requirements = list(requirements)?;
        check(!requirements.is_empty(), || {
            "runOnRequirements is empty".to_owned()
        })?;
        for requirement in &requirements {
            if self.satisfies(&object(requirement)?)? {
                return Ok(());
            }
        }
        Err(Stop::Skipped(format!(
            "Server (version={}, topology={}, auth={}) does not meet test requirements",
            self.version, self.topology, self.is_authenticated
        )))
    }

    /// `isSatisfied(...)`.
    fn satisfies(&self, o: &PhpArray) -> Checked<bool> {
        has_only_keys(
            o,
            &[
                "minServerVersion",
                "maxServerVersion",
                "topologies",
                "serverParameters",
                "auth",
                "serverless",
                "csfle",
            ],
        )?;
        let version_of = |value: &Value| version(&string(value)?);
        let min = optional(o, "minServerVersion", version_of)?;
        let max = optional(o, "maxServerVersion", version_of)?;
        let topologies = optional(o, "topologies", strings)?;
        for name in topologies.iter().flatten() {
            check(TOPOLOGIES.contains(&name.as_str()), || {
                format!("Unknown topology: {name}")
            })?;
        }
        let parameters = optional(o, "serverParameters", object)?.unwrap_or_default();
        let auth = optional(o, "auth", boolean)?;
        let serverless = optional(o, "serverless", string)?;
        let csfle = optional(o, "csfle", boolean)?;
        let actual = version(&self.version)?;
        let has_topology = topologies.is_none_or(|names| {
            names.iter().any(|name| {
                name == self.topology
                    || (name == "sharded" && self.topology == "sharded-replicaset")
            })
        });
        Ok(min.is_none_or(|min| actual >= min)
            && max.is_none_or(|max| actual <= max)
            && has_topology
            && self.has_parameters(&parameters)?
            && auth.is_none_or(|auth| auth == self.is_authenticated)
            && serverless.as_deref() != Some("require")
            // The port has no client-side encryption.
            && csfle != Some(true))
    }

    fn has_parameters(&self, expected: &PhpArray) -> Checked<bool> {
        for (name, expected) in expected {
            let name = string_key(name);
            let Some(actual) = field(&self.parameters, &name) else {
                return fail(format!("The server has no parameter \"{name}\""));
            };
            let constraint =
                Matches::with_options(expected, None, ExtraRootKeys::Allowed, Operators::Compared);
            if !constraint.evaluate(&actual)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
