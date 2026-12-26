//! Upstream: mongodb/mongodb tests/Builder/Expression/SetIntersectionOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{Pipeline, expression, query, stage};

use crate::builder::support::assert_same_pipeline;

#[test]
fn testElementsArrayExample() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::project(php_array![
        "flowerFieldA" => 1,
        "flowerFieldB" => 1,
        "commonToBoth" => expression::set_intersection(php_array![
            expression::array_field_path("flowerFieldA")?,
            expression::array_field_path("flowerFieldB")?,
        ])?,
        "_id" => 0,
    ])?])?;
    assert_same_pipeline(
        "expression",
        "SetIntersectionElementsArrayExample",
        &pipeline,
    )
}

#[test]
fn testRetrieveDocumentsForRolesGrantedToTheCurrentUser() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::r#match(php_array![query::expr(
        expression::not(expression::eq(
            expression::set_intersection(php_array![
                expression::array_field_path("allowedRoles")?,
                expression::variable("USER_ROLES.role")?,
            ])?,
            php_array![],
        )?)?
    )?])?])?;
    assert_same_pipeline(
        "expression",
        "SetIntersectionRetrieveDocumentsForRolesGrantedToTheCurrentUser",
        &pipeline,
    )
}
