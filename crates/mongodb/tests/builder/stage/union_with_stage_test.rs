//! Upstream: mongodb/mongodb tests/Builder/Stage/UnionWithStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testReport1AllSalesByYearAndStoresAndItems() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set(php_array!["_id" => "2017"])?,
        stage::union_with(
            "sales_2018",
            Pipeline::new(&php_array![stage::set(php_array!["_id" => "2018"])?])?,
        )?,
        stage::union_with(
            "sales_2019",
            Pipeline::new(&php_array![stage::set(php_array!["_id" => "2019"])?])?,
        )?,
        stage::union_with(
            "sales_2020",
            Pipeline::new(&php_array![stage::set(php_array!["_id" => "2020"])?])?,
        )?,
        stage::sort(php_array!["_id" => Sort::Asc, "store" => Sort::Asc, "item" => Sort::Asc])?,
    ])?;
    assert_same_pipeline(
        "stage",
        "UnionWithReport1AllSalesByYearAndStoresAndItems",
        &pipeline,
    )
}

#[test]
fn testReport2AggregatedSalesByItems() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::union_with("sales_2018", Optional::Undefined)?,
        stage::union_with("sales_2019", Optional::Undefined)?,
        stage::union_with("sales_2020", Optional::Undefined)?,
        stage::group(
            expression::string_field_path("item")?,
            php_array![
                "total" => accumulator::sum(expression::number_field_path("quantity")?)?,
            ],
        )?,
        stage::sort(php_array!["total" => Sort::Desc])?,
    ])?;
    assert_same_pipeline("stage", "UnionWithReport2AggregatedSalesByItems", &pipeline)
}
