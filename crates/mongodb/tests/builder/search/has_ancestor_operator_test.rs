//! Upstream: mongodb/mongodb tests/Builder/Search/HasAncestorOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::has_ancestor(
            "funding_rounds",
            search::equals(
                "funding_rounds.funded_year",
                2005,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        object(php_array!["path" => "funding_rounds.investments"]),
        true,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("search", "HasAncestorExample", &pipeline)
}
