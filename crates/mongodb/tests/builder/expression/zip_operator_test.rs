//! Upstream: mongodb/mongodb tests/Builder/Expression/ZipOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testFilteringAndPreservingIndexes() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => false,
        "pages" => expression::filter(
            expression::zip(
                php_array![
                    expression::array_field_path("pages")?,
                    expression::range(
                        0,
                        expression::size(expression::array_field_path("pages")?)?,
                        Optional::Undefined,
                    )?,
                ],
                Optional::Undefined,
                Optional::Undefined,
            )?,
            expression::r#let(
                object(php_array![
                    "page" => expression::array_elem_at(
                        expression::variable("pageWithIndex")?,
                        0,
                    )?,
                ]),
                expression::gte(expression::variable("page.reviews")?, 1)?,
            )?,
            "pageWithIndex",
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ZipFilteringAndPreservingIndexes", &pipeline)
}

#[test]
fn testMatrixTransposition() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "_id" => false,
        "transposed" => expression::zip(
            php_array![
                expression::array_elem_at(expression::array_field_path("matrix")?, 0)?,
                expression::array_elem_at(expression::array_field_path("matrix")?, 1)?,
                expression::array_elem_at(expression::array_field_path("matrix")?, 2)?,
            ],
            Optional::Undefined,
            Optional::Undefined,
        )?,
    ])?])?;
    assert_same_pipeline("expression", "ZipMatrixTransposition", &pipeline)
}
