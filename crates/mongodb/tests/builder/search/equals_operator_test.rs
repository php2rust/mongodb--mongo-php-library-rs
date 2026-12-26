//! Upstream: mongodb/mongodb tests/Builder/Search/EqualsOperatorTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_mongodb_mongodb::builder::{Optional, Pipeline, search, stage};

use crate::builder::support::{assert_same_pipeline, binary, object_id, utc_date_time};

#[test]
fn testBoolean() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        stage::search(
            search::equals(
                "verified_user",
                true,
                Optional::Undefined,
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
        stage::project(php_array![
            "name" => 1,
            "_id" => 0,
            "score" => php_array!["$meta" => "searchScore"],
        ])?,
    ])?;
    assert_same_pipeline("search", "EqualsBoolean", &pipeline)
}

#[test]
fn testDate() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::equals(
            "account_created",
            utc_date_time(1_651_640_468_000),
            Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "EqualsDate", &pipeline)
}

#[test]
fn testNull() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::equals(
            "job_title",
            Value::Null,
            Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "EqualsNull", &pipeline)
}

#[test]
fn testNumber() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::equals(
            "employee_number",
            259,
            Optional::Undefined,
            Optional::Undefined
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
    )?])?;
    assert_same_pipeline("search", "EqualsNumber", &pipeline)
}

#[test]
fn testObjectId() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::equals(
            "teammates",
            object_id("5a9427648b0beebeb69589a1"),
            Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "EqualsObjectId", &pipeline)
}

#[test]
fn testString() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::equals("name", "jim hall", Optional::Undefined, Optional::Undefined)?,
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
    )?])?;
    assert_same_pipeline("search", "EqualsString", &pipeline)
}

#[test]
fn testUUID() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![stage::search(
        search::equals(
            "uuid",
            binary(
                &[
                    0xfa, 0xc3, 0x22, 0x60, 0xb5, 0x11, 0x4c, 0x69, 0x84, 0x85, 0xa2, 0xbe, 0x5b,
                    0x7d, 0xda, 0x9e,
                ],
                4,
            ),
            Optional::Undefined,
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
    )?])?;
    assert_same_pipeline("search", "EqualsUUID", &pipeline)
}
