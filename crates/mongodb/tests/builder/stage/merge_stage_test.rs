//! Upstream: mongodb/mongodb tests/Builder/Stage/MergeStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object, utc_date_time};

#[test]
fn testMergeResultsFromMultipleCollections() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            expression::string_field_path("quarter")?,
            php_array![
                "purchased" => accumulator::sum(expression::int_field_path("qty")?)?,
            ],
        )?,
        stage::merge(
            "quarterlyreport",
            "_id",
            Optional::Undefined,
            "merge",
            "insert"
        )?,
    ])?;
    assert_same_pipeline(
        "stage",
        "MergeMergeResultsFromMultipleCollections",
        &pipeline,
    )
}

#[test]
fn testOnDemandMaterializedViewInitialCreation() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::group(
            object(php_array![
                "fiscal_year" => expression::string_field_path("fiscal_year")?,
                "dept" => expression::string_field_path("dept")?,
            ]),
            php_array![
                "salaries" => accumulator::sum(expression::number_field_path("salary")?)?,
            ],
        )?,
        stage::merge(
            object(php_array!["db" => "reporting", "coll" => "budgets"]),
            "_id",
            Optional::Undefined,
            "replace",
            "insert",
        )?,
    ])?;
    assert_same_pipeline(
        "stage",
        "MergeOnDemandMaterializedViewInitialCreation",
        &pipeline,
    )
}

#[test]
fn testOnDemandMaterializedViewUpdateReplaceData() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["fiscal_year" => query::gte(2019)?])?,
        stage::group(
            object(php_array![
                "fiscal_year" => expression::string_field_path("fiscal_year")?,
                "dept" => expression::string_field_path("dept")?,
            ]),
            php_array![
                "salaries" => accumulator::sum(expression::number_field_path("salary")?)?,
            ],
        )?,
        stage::merge(
            object(php_array!["db" => "reporting", "coll" => "budgets"]),
            "_id",
            Optional::Undefined,
            "replace",
            "insert",
        )?,
    ])?;
    assert_same_pipeline(
        "stage",
        "MergeOnDemandMaterializedViewUpdateReplaceData",
        &pipeline,
    )
}

#[test]
fn testOnlyInsertNewData() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array!["fiscal_year" => 2019])?,
        stage::group(
            object(php_array![
                "fiscal_year" => expression::string_field_path("fiscal_year")?,
                "dept" => expression::string_field_path("dept")?,
            ]),
            php_array![
                "employees" => accumulator::push(expression::number_field_path("employee")?)?,
            ],
        )?,
        stage::project(php_array![
            "_id" => 0,
            "dept" => expression::field_path("_id.dept")?,
            "fiscal_year" => expression::field_path("_id.fiscal_year")?,
            "employees" => 1,
        ])?,
        stage::merge(
            object(php_array!["db" => "reporting", "coll" => "orgArchive"]),
            php_array!["dept", "fiscal_year"],
            Optional::Undefined,
            "fail",
            Optional::Undefined,
        )?,
    ])?;
    assert_same_pipeline("stage", "MergeOnlyInsertNewData", &pipeline)
}

#[test]
fn testUseThePipelineToCustomizeTheMerge() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::r#match(php_array![
            "date" => php_array![
                query::gte(utc_date_time(1_557_187_200_000))?,
                query::lt(utc_date_time(1_557_273_600_000))?,
            ],
        ])?,
        stage::project(php_array![
            "_id" => expression::date_to_string(
                expression::date_field_path("date")?,
                "%Y-%m",
                Optional::Undefined,
                Optional::Undefined,
            )?,
            "thumbsup" => 1,
            "thumbsdown" => 1,
        ])?,
        stage::merge(
            "monthlytotals",
            "_id",
            Optional::Undefined,
            Pipeline::new(&php_array![stage::add_fields(php_array![
                "thumbsup" => expression::add(php_array![
                    expression::number_field_path("thumbsup")?,
                    expression::variable("new.thumbsup")?,
                ])?,
                "thumbsdown" => expression::add(php_array![
                    expression::number_field_path("thumbsdown")?,
                    expression::variable("new.thumbsdown")?,
                ])?,
            ])?])?,
            "insert",
        )?,
    ])?;
    assert_same_pipeline("stage", "MergeUseThePipelineToCustomizeTheMerge", &pipeline)
}

#[test]
fn testUseVariablesToCustomizeTheMerge() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::merge(
        "cakeSales",
        Optional::Undefined,
        object(php_array!["year" => "2020"]),
        Pipeline::new(&php_array![stage::add_fields(
            php_array!["salesYear" => expression::variable("year")?]
        )?])?,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "MergeUseVariablesToCustomizeTheMerge", &pipeline)
}
