//! Upstream: mongodb/mongodb tests/Builder/Accumulator/AccumulatorAccumulatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, accumulator, expression, stage};

use crate::builder::support::{assert_same_pipeline, object};

#[test]
fn testUseAccumulatorToImplementTheAvgOperator() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        expression::field_path("author")?,
        php_array![
            "avgCopies" => accumulator::accumulator(
                r"function() {
    return { count: 0, sum: 0 }
}",
                r"function(state, numCopies) {
    return { count: state.count + 1, sum: state.sum + numCopies }
}",
                php_array![expression::field_path("copies")?],
                r"function(state1, state2) {
    return {
        count: state1.count + state2.count,
        sum: state1.sum + state2.sum
    }
}",
                "js",
                Optional::Undefined,
                r"function(state) {
    return (state.sum / state.count)
}",
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "AccumulatorUseAccumulatorToImplementTheAvgOperator",
        &pipeline,
    )
}

#[test]
fn testUseInitArgsToVaryTheInitialStateByGroup() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::group(
        object(php_array!["city" => expression::field_path("city")?]),
        php_array![
            "restaurants" => accumulator::accumulator(
                r"function(city, userProfileCity) {
    return { max: city === userProfileCity ? 3 : 1, restaurants: [] }
}",
                r"function(state, restaurantName) {
    if (state.restaurants.length < state.max) {
        state.restaurants.push(restaurantName);
    }
    return state;
}",
                php_array![expression::field_path("name")?],
                r"function(state1, state2) {
    return {
        max: state1.max,
        restaurants: state1.restaurants.concat(state2.restaurants).slice(0, state1.max)
    }
}",
                "js",
                php_array![expression::field_path("city")?, "Bettles"],
                r"function(state) {
    return state.restaurants
}",
            )?,
        ],
    )?])?;
    assert_same_pipeline(
        "accumulator",
        "AccumulatorUseInitArgsToVaryTheInitialStateByGroup",
        &pipeline,
    )
}
