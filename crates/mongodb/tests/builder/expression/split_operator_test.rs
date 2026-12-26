//! Upstream: mongodb/mongodb tests/Builder/Expression/SplitOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object, regex};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::project(php_array![
            "city_state" => expression::split(
                expression::string_field_path("city")?,
                ", ",
            )?,
            "qty" => 1,
        ])?,
        stage::unwind(
            expression::array_field_path("city_state")?,
            Optional::Undefined,
            Optional::Undefined,
        )?,
        stage::r#match(php_array!["city_state" => regex("[A-Z]{2}", "")])?,
        stage::group(
            object(php_array!["state" => expression::string_field_path("city_state")?]),
            php_array![
                "total_qty" => accumulator::sum(expression::int_field_path("qty")?)?,
            ],
        )?,
        stage::sort(php_array!["total_qty" => Sort::Desc])?,
    ])?;
    assert_same_pipeline("expression", "SplitExample", &pipeline)
}
