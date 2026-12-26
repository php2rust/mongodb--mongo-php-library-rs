//! Upstream: mongodb/mongodb tests/Builder/Accumulator/DerivativeAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, Sort, TimeUnit, accumulator, expression, query, stage,
};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::set_window_fields(
            object(php_array!["timeStamp" => Sort::Asc]),
            object(php_array![
                "truckAverageSpeed" => accumulator::output_window(
                    accumulator::derivative(
                        expression::number_field_path("miles")?,
                        TimeUnit::Hour,
                    )?,
                    Optional::Undefined,
                    php_array![-30, 0],
                    TimeUnit::Second,
                )?,
            ]),
            expression::string_field_path("truckID")?,
        )?,
        stage::r#match(php_array!["truckAverageSpeed" => query::gt(50)?])?,
    ])?;
    assert_same_pipeline("accumulator", "DerivativeExample", &pipeline)
}
