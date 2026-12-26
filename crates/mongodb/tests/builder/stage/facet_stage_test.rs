//! Upstream: mongodb/mongodb tests/Builder/Stage/FacetStageTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, query, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::facet(php_array![
        "categorizedByYears(Auto)" => Pipeline::new(&php_array![stage::bucket_auto(
            expression::string_field_path("year")?,
            4,
            Optional::Undefined,
            Optional::Undefined,
        )?])?,
        "categorizedByTags" => Pipeline::new(&php_array![
            stage::unwind(
                expression::array_field_path("tags")?,
                Optional::Undefined,
                Optional::Undefined,
            )?,
            stage::sort_by_count(expression::array_field_path("tags")?)?,
        ])?,
        "categorizedByPrice" => Pipeline::new(&php_array![
            stage::r#match(php_array!["price" => query::exists(true)?])?,
            stage::bucket(
                expression::number_field_path("price")?,
                php_array![0, 150, 200, 300, 400],
                "Other",
                object(php_array![
                    "count" => accumulator::sum(1)?,
                    "titles" => accumulator::push(expression::string_field_path("title")?)?,
                ]),
            )?,
        ])?,
    ])?])?;
    assert_same_pipeline("stage", "FacetExample", &pipeline)
}
