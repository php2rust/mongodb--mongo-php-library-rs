//! Upstream: mongodb/mongodb tests/Builder/Search/EmbeddedDocumentOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, expression, search, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testBasic() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::embedded_document(
                "items",
                search::compound(
                    php_array![search::text(
                        "items.tags",
                        "school",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?],
                    Optional::Undefined,
                    php_array![search::text(
                        "items.name",
                        "backpack",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?],
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                object(php_array!["embedded" => object(php_array!["aggregate" => "mean"])]),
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
        stage::limit(5)?,
        stage::project(php_array![
            "items.name" => 1,
            "items.tags" => 1,
            "_id" => 0,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "EmbeddedDocumentBasic", &pipeline)
}

#[test]
fn testFacet() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search_meta(
        search::facet(
            object(php_array![
                "purchaseMethodFacet" => object(php_array!["type" => "string", "path" => "purchaseMethod"]),
            ]),
            search::embedded_document(
                "items",
                search::compound(
                    php_array![search::text(
                        "items.tags",
                        "school",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?],
                    Optional::Undefined,
                    php_array![search::text(
                        "items.name",
                        "backpack",
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                        Optional::Undefined,
                    )?],
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                Optional::Undefined,
            )?,
        )?,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
        Optional::Undefined,
    )?])?;
    assert_same_pipeline("search", "EmbeddedDocumentFacet", &pipeline)
}

#[test]
fn testQueryAndSort() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::embedded_document(
                "items",
                search::text(
                    "items.name",
                    "laptop",
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                Optional::Undefined,
            )?,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
            php_array!["items.tags" => Sort::Asc],
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::limit(5)?,
        stage::project(php_array![
            "items.name" => 1,
            "items.tags" => 1,
            "_id" => 0,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "EmbeddedDocumentQueryAndSort", &pipeline)
}

#[test]
fn testQueryForMatchingEmbeddedDocumentsOnly() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::embedded_document(
                "items",
                search::compound(
                    php_array![
                        search::range(
                            "items.quantity",
                            2,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                        search::exists("items.price", Optional::Undefined)?,
                        search::text(
                            "items.tags",
                            "school",
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                            Optional::Undefined,
                        )?,
                    ],
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                    Optional::Undefined,
                )?,
                Optional::Undefined,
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
        stage::project(php_array![
            "_id" => 0,
            "storeLocation" => 1,
            "items" => expression::filter(
                expression::array_field_path("items")?,
                expression::and(php_array![
                    expression::if_null(php_array!["$$this.price", "false"])?,
                    expression::gt(expression::variable("this.quantity")?, 2)?,
                    expression::r#in("office", expression::variable("this.tags")?)?,
                ])?,
                Optional::Undefined,
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ])?,
    ])?;
    assert_same_pipeline(
        "search",
        "EmbeddedDocumentQueryForMatchingEmbeddedDocumentsOnly",
        &pipeline,
    )
}
