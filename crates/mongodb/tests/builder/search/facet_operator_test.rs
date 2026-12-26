//! Upstream: mongodb/mongodb tests/Builder/Search/FacetOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, search, stage, variable};

use crate::builder::support::{assert_same_pipeline, object, utc_date_time};

#[test]
fn testFacet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::facet(
                object(php_array![
                    "genresFacet" => object(php_array!["type" => "string", "path" => "genres"]),
                ]),
                search::near(
                    "released",
                    utc_date_time(930_787_200_000),
                    7_776_000_000,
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
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(2)?,
        stage::facet(php_array![
            "docs" => php_array![stage::project(php_array!["title" => 1, "released" => 1])?],
            "meta" => php_array![
                stage::replace_with(variable::variable("SEARCH_META")?)?,
                stage::limit(1)?,
            ],
        ])?,
        stage::set(php_array![
            "meta" => expression::array_elem_at(expression::array_field_path("meta")?, 0)?,
        ])?,
    ])?;
    assert_same_pipeline("search", "FacetFacet", &pipeline)
}

#[test]
fn testInterFacetFilterExclusionExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "accommodatesFacet" => object(php_array![
                    "path" => "accommodates",
                    "type" => "number",
                    "boundaries" => php_array![1, 2, 4, 8],
                ]),
                "cancellationFacet" => object(php_array!["path" => "cancellation_policy", "type" => "string"]),
                "roomTypeFacet" => object(php_array!["path" => "room_type", "type" => "string"]),
            ]),
            search::compound(
                php_array![search::text(
                    "description",
                    "new york city",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?],
                Optional::Undefined,
                Optional::Undefined,
                php_array![search::equals(
                    "cancellation_policy",
                    "moderate",
                    Optional::Undefined,
                    "accommodatesFacet",
                )?],
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("search", "FacetInterFacetFilterExclusionExample", &pipeline)
}

#[test]
fn testMultiSelectFacetingExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "accommodatesFacet" => object(php_array![
                    "path" => "accommodates",
                    "type" => "number",
                    "boundaries" => php_array![1, 2, 4, 8],
                ]),
                "cancellationFacet" => object(php_array!["path" => "cancellation_policy", "type" => "string"]),
                "roomTypeFacet" => object(php_array!["path" => "room_type", "type" => "string"]),
            ]),
            search::compound(
                php_array![search::text(
                    "description",
                    "new york city",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?],
                Optional::Undefined,
                Optional::Undefined,
                php_array![search::equals(
                    "cancellation_policy",
                    "moderate",
                    Optional::Undefined,
                    "cancellationFacet",
                )?],
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("search", "FacetMultiSelectFacetingExample", &pipeline)
}
