//! Upstream: mongodb/mongodb tests/Builder/Stage/RedactStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testEvaluateAccessAtEveryDocumentLevel() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["year" => 2014])?,
        stage::redact(expression::cond(
            expression::gt(
                expression::size(expression::set_intersection(php_array![
                    expression::array_field_path("tags")?,
                    php_array!["STLW", "G"]
                ])?)?,
                0,
            )?,
            expression::variable("DESCEND")?,
            expression::variable("PRUNE")?,
        )?)?,
    ])?;
    assert_same_pipeline(
        "stage",
        "RedactEvaluateAccessAtEveryDocumentLevel",
        &pipeline,
    )
}

#[test]
fn testExcludeAllFieldsAtAGivenLevel() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["status" => "A"])?,
        stage::redact(expression::cond(
            expression::eq(expression::int_field_path("level")?, 5)?,
            expression::variable("PRUNE")?,
            expression::variable("DESCEND")?,
        )?)?,
    ])?;
    assert_same_pipeline("stage", "RedactExcludeAllFieldsAtAGivenLevel", &pipeline)
}
