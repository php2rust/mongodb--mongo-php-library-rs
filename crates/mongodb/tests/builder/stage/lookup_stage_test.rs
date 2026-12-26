//! Upstream: mongodb/mongodb tests/Builder/Stage/LookupStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testPerformAConciseCorrelatedSubqueryWithLookup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::lookup(
        "matches",
        "restaurants",
        "restaurant_name",
        "name",
        object(php_array!["orders_drink" => expression::field_path("drink")?]),
        Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
            expression::r#in(
                expression::variable("orders_drink")?,
                expression::field_path("beverages")?,
            )?
        )?])?])?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "LookupPerformAConciseCorrelatedSubqueryWithLookup",
        &pipeline,
    )
}

#[test]
fn testPerformASingleEqualityJoinWithLookup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::lookup(
        "inventory_docs",
        "inventory",
        "item",
        "sku",
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline(
        "stage",
        "LookupPerformASingleEqualityJoinWithLookup",
        &pipeline,
    )
}

#[test]
fn testPerformAnUncorrelatedSubqueryWithLookup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::lookup(
        "holidays",
        "holidays",
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Pipeline::new(&php_array![
            stage::r#match(php_array!["year" => 2018])?,
            stage::project(php_array![
                "_id" => 0,
                "date" => object(php_array![
                    "name" => expression::string_field_path("name")?,
                    "date" => expression::date_field_path("date")?,
                ]),
            ])?,
            stage::replace_root(expression::object_field_path("date")?)?,
        ])?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "LookupPerformAnUncorrelatedSubqueryWithLookup",
        &pipeline,
    )
}

#[test]
fn testPerformMultipleJoinsAndACorrelatedSubqueryWithLookup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::lookup(
        "stockdata",
        "warehouses",
        Optional::Undefined,
        Optional::Undefined,
        object(php_array![
            "order_item" => expression::field_path("item")?,
            "order_qty" => expression::int_field_path("ordered")?,
        ]),
        Pipeline::new(&php_array![
            stage::r#match(php_array![query::expr(expression::and(php_array![
                expression::eq(
                    expression::string_field_path("stock_item")?,
                    expression::variable("order_item")?,
                )?,
                expression::gte(
                    expression::int_field_path("instock")?,
                    expression::variable("order_qty")?,
                )?,
            ])?)?])?,
            stage::project(php_array!["stock_item" => 0, "_id" => 0])?,
        ])?,
    )?])?;
    assert_same_pipeline(
        "stage",
        "LookupPerformMultipleJoinsAndACorrelatedSubqueryWithLookup",
        &pipeline,
    )
}

#[test]
fn testUseLookupWithAnArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::lookup(
        "enrollee_info",
        "members",
        "enrollmentlist",
        "name",
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("stage", "LookupUseLookupWithAnArray", &pipeline)
}

#[test]
fn testUseLookupWithMergeObjects() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::lookup(
            "fromItems",
            "items",
            "item",
            "item",
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::replace_root(expression::merge_objects(php_array![
            expression::array_elem_at(expression::array_field_path("fromItems")?, 0)?,
            expression::variable("ROOT")?,
        ])?)?,
        stage::project(php_array!["fromItems" => 0])?,
    ])?;
    assert_same_pipeline("stage", "LookupUseLookupWithMergeObjects", &pipeline)
}
