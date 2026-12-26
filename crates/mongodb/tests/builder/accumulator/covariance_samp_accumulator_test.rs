//! Upstream: mongodb/mongodb tests/Builder/Accumulator/CovarianceSampAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, Sort, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::set_window_fields(
        object(php_array!["orderDate" => Sort::Asc]),
        object(php_array![
            "covarianceSampForState" => accumulator::output_window(
                accumulator::covariance_samp(
                    expression::year(
                        expression::date_field_path("orderDate")?,
                        Optional::Undefined,
                    )?,
                    expression::int_field_path("quantity")?,
                )?,
                php_array!["unbounded", "current"],
                Optional::Undefined,
                Optional::Undefined,
            )?,
        ]),
        expression::string_field_path("state")?,
    )?])?;
    assert_same_pipeline("accumulator", "CovarianceSampExample", &pipeline)
}
