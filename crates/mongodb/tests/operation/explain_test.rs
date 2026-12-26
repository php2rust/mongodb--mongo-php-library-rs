//! Upstream: mongodb/mongodb tests/Operation/ExplainTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown};
use php2rs_mongodb_mongodb::operation::{Explain, Explainable};

use crate::support::*;

/// `$this->createStub(Explainable::class)`.
struct Stub;

impl Explainable for Stub {
    fn command_document(&self) -> Result<PhpArray, Thrown> {
        Ok(PhpArray::new())
    }
}

#[test]
fn testConstructorOptionTypeChecks() {
    option_type_checks(
        vec![
            ("readPreference", invalid_read_preference_values(false)),
            ("session", invalid_session_values(false)),
            ("typeMap", invalid_array_values(false)),
            ("verbosity", invalid_string_values(false)),
        ],
        |options| Explain::new(&database_name(), &Stub, options),
    );
}
