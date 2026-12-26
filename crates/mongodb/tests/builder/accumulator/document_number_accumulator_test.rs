//! Upstream: mongodb/mongodb tests/Builder/Accumulator/DocumentNumberAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testDocumentNumberForEachState() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["quantity" => Sort::Desc]),
        object(php_array!["documentNumberForState" => accumulator::document_number()?]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "DocumentNumberDocumentNumberForEachState",
        &pipeline,
    )
}
