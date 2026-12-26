//! Upstream: mongodb/mongodb tests/Builder/Stage/BucketStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, accumulator, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testBucketByYearAndFilterByBucketResults() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::bucket(
            expression::field_path("year_born")?,
            php_array![1840, 1850, 1860, 1870, 1880],
            "Other",
            object(php_array![
                "count" => accumulator::sum(1)?,
                "artists" => accumulator::push(object(php_array![
                    "name" => expression::concat(php_array![
                        expression::string_field_path("first_name")?,
                        " ",
                        expression::string_field_path("last_name")?,
                    ])?,
                    "year_born" => expression::field_path("year_born")?,
                ]))?,
            ]),
        )?,
        stage::r#match(php_array!["count" => query::gt(3)?])?,
    ])?;
    assert_same_pipeline(
        "stage",
        "BucketBucketByYearAndFilterByBucketResults",
        &pipeline,
    )
}

#[test]
fn testUseBucketWithFacetToBucketByMultipleFields() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::facet(php_array![
        "price" => Pipeline::new(&php_array![stage::bucket(
            expression::number_field_path("price")?,
            php_array![0, 200, 400],
            "Other",
            object(php_array![
                "count" => accumulator::sum(1)?,
                "artwork" => accumulator::push(object(php_array![
                    "title" => expression::string_field_path("title")?,
                    "price" => expression::string_field_path("price")?,
                ]))?,
                "averagePrice" => accumulator::avg(expression::number_field_path("price")?)?,
            ]),
        )?])?,
        "year" => Pipeline::new(&php_array![stage::bucket(
            expression::string_field_path("year")?,
            php_array![1890, 1910, 1920, 1940],
            "Unknown",
            object(php_array![
                "count" => accumulator::sum(1)?,
                "artwork" => accumulator::push(object(php_array![
                    "title" => expression::string_field_path("title")?,
                    "year" => expression::string_field_path("year")?,
                ]))?,
            ]),
        )?])?,
    ])?])?;
    assert_same_pipeline(
        "stage",
        "BucketUseBucketWithFacetToBucketByMultipleFields",
        &pipeline,
    )
}
