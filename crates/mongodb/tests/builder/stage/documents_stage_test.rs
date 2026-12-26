//! Upstream: mongodb/mongodb tests/Builder/Stage/DocumentsStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, document, object};

#[test]
fn testTestAPipelineStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::documents(php_array![
            object(php_array!["x" => 10]),
            object(php_array!["x" => 2]),
            object(php_array!["x" => 5]),
        ])?,
        stage::bucket_auto(
            expression::int_field_path("x")?,
            4,
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?;
    assert_same_pipeline("stage", "DocumentsTestAPipelineStage", &pipeline)
}

#[test]
fn testUseADocumentsStageInALookupStage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![])?,
        stage::lookup(
            "city_state",
            Optional::Undefined,
            "zip",
            "zip_id",
            Optional::Undefined,
            Pipeline::new(&php_array![stage::documents(php_array![
                document(&object(
                    php_array!["zip_id" => 94301, "name" => "Palo Alto, CA"]
                )),
                document(&object(
                    php_array!["zip_id" => 10019, "name" => "New York, NY"]
                )),
            ])?])?,
        )?,
    ])?;
    assert_same_pipeline(
        "stage",
        "DocumentsUseADocumentsStageInALookupStage",
        &pipeline,
    )
}
