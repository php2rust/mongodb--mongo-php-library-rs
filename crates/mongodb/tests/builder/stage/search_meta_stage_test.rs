//! Upstream: mongodb/mongodb tests/Builder/Stage/SearchMetaStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, object, utc_date_time};

#[test]
fn testAutocompleteBucketResultsThroughFacetQueries() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "titleFacet" => object(php_array!["type" => "string", "path" => "title"]),
            ]),
            search::autocomplete(
                "title",
                "Gravity",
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
    assert_same_pipeline(
        "stage",
        "SearchMetaAutocompleteBucketResultsThroughFacetQueries",
        &pipeline,
    )
}

#[test]
fn testDateFacet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "yearFacet" => object(php_array![
                    "type" => "date",
                    "path" => "released",
                    "boundaries" => php_array![
                        utc_date_time(946_684_800_000),
                        utc_date_time(1_104_537_600_000),
                        utc_date_time(1_262_304_000_000),
                        utc_date_time(1_420_070_400_000),
                    ],
                    "default" => "other",
                ]),
            ]),
            search::range(
                "released",
                Optional::Undefined,
                utc_date_time(946_684_800_000),
                Optional::Undefined,
                utc_date_time(1_422_662_400_000),
                Optional::Undefined,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "SearchMetaDateFacet", &pipeline)
}

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::range(
            "year",
            Optional::Undefined,
            1998,
            1999,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        Optional::Undefined,
        object(php_array!["type" => "total"]),
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "SearchMetaExample", &pipeline)
}

#[test]
fn testMetadataResults() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "directorsFacet" => object(php_array!["type" => "string", "path" => "directors", "numBuckets" => 7]),
                "yearFacet" => object(php_array![
                    "type" => "number",
                    "path" => "year",
                    "boundaries" => php_array![2000, 2005, 2010, 2015],
                ]),
            ]),
            search::range(
                "released",
                Optional::Undefined,
                utc_date_time(946_684_800_000),
                Optional::Undefined,
                utc_date_time(1_422_662_400_000),
                Optional::Undefined,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "SearchMetaMetadataResults", &pipeline)
}

#[test]
fn testYearFacet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "yearFacet" => object(php_array![
                    "type" => "number",
                    "path" => "year",
                    "boundaries" => php_array![1980, 1990, 2000],
                    "default" => "other",
                ]),
            ]),
            search::range(
                "year",
                Optional::Undefined,
                1980,
                Optional::Undefined,
                2000,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "SearchMetaYearFacet", &pipeline)
}
