//! Upstream: mongodb/mongodb tests/Builder/Stage/GroupStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, Sort, accumulator, expression, query, stage,
};

use crate::builder::support::{assert_same_pipeline, utc_date_time};

#[test]
fn testCalculateCountSumAndAverage() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![
            "date" => php_array![
                query::gte(utc_date_time(1_388_534_400_000))?,
                query::lt(utc_date_time(1_420_070_400_000))?,
            ],
        ])?,
        stage::group(
            expression::date_to_string(
                expression::date_field_path("date")?,
                "%Y-%m-%d",
                Optional::Undefined,
                Optional::Undefined,
            )?,
            php_array![
                "totalSaleAmount" => accumulator::sum(expression::multiply(php_array![
                    expression::number_field_path("price")?,
                    expression::number_field_path("quantity")?,
                ])?)?,
                "averageQuantity" => accumulator::avg(expression::number_field_path("quantity")?)?,
                "count" => accumulator::sum(1)?,
            ],
        )?,
        stage::sort(php_array!["totalSaleAmount" => Sort::Desc])?,
    ])?;
    assert_same_pipeline("stage", "GroupCalculateCountSumAndAverage", &pipeline)
}

#[test]
fn testCountTheNumberOfDocumentsInACollection() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        Value::Null,
        php_array!["count" => accumulator::count()?]
    )?])?;
    assert_same_pipeline(
        "stage",
        "GroupCountTheNumberOfDocumentsInACollection",
        &pipeline,
    )
}

#[test]
fn testGroupByItemHaving() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            expression::field_path("item")?,
            php_array![
                "totalSaleAmount" => accumulator::sum(expression::multiply(php_array![
                    expression::number_field_path("price")?,
                    expression::number_field_path("quantity")?,
                ])?)?,
            ],
        )?,
        stage::r#match(php_array!["totalSaleAmount" => query::gte(100)?])?,
    ])?;
    assert_same_pipeline("stage", "GroupGroupByItemHaving", &pipeline)
}

#[test]
fn testGroupByNull() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        Value::Null,
        php_array![
            "totalSaleAmount" => accumulator::sum(expression::multiply(php_array![
                expression::number_field_path("price")?,
                expression::number_field_path("quantity")?,
            ])?)?,
            "averageQuantity" => accumulator::avg(expression::number_field_path("quantity")?)?,
            "count" => accumulator::sum(1)?,
        ],
    )?])?;
    assert_same_pipeline("stage", "GroupGroupByNull", &pipeline)
}

#[test]
fn testGroupDocumentsByAuthor() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            expression::field_path("author")?,
            php_array!["books" => accumulator::push(expression::variable("ROOT")?)?],
        )?,
        stage::add_fields(php_array![
            "totalCopies" => expression::sum(php_array![expression::number_field_path("books.copies")?])?,
        ])?,
    ])?;
    assert_same_pipeline("stage", "GroupGroupDocumentsByAuthor", &pipeline)
}

#[test]
fn testPivotData() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("author")?,
        php_array!["books" => accumulator::push(expression::string_field_path("title")?)?],
    )?])?;
    assert_same_pipeline("stage", "GroupPivotData", &pipeline)
}

#[test]
fn testRetrieveDistinctValues() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::string_field_path("item")?,
        php_array![]
    )?])?;
    assert_same_pipeline("stage", "GroupRetrieveDistinctValues", &pipeline)
}
