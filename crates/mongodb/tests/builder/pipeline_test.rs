//! Upstream: mongodb/mongodb tests/Builder/PipelineTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_mongodb_mongodb::builder::Pipeline;

use crate::builder::support::{assert_invalid_argument, stub};

const STAGE: &str = "MongoDB\\Builder\\Type\\StageInterface";

/// `iterator_to_array($pipeline)`.
fn stages(pipeline: &Value) -> PhpArray {
    pipeline
        .as_object()
        .and_then(|object| object.downcast_ref::<Pipeline>())
        .expect("a pipeline")
        .stages()
        .clone()
}

#[test]
fn testEmptyPipeline() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![php_array![]])?;
    assert_eq!(stages(&pipeline), PhpArray::new());
    Ok(())
}

#[test]
fn testFromArray() -> Result<(), Thrown> {
    let pipeline = Pipeline::new(&php_array![
        php_array!["$match" => php_array!["tag" => "foo"]],
        php_array![
            php_array!["$sort" => php_array!["_id" => 1]],
            php_array!["$skip" => 10],
        ],
        php_array!["$limit" => 5],
    ])?;
    assert_eq!(
        stages(&pipeline),
        php_array![
            php_array!["$match" => php_array!["tag" => "foo"]],
            php_array!["$sort" => php_array!["_id" => 1]],
            php_array!["$skip" => 10],
            php_array!["$limit" => 5],
        ]
    );
    Ok(())
}

#[test]
fn testMergingPipeline() -> Result<(), Thrown> {
    let mocks: Vec<Value> = (0..8).map(|_| stub(STAGE)).collect();
    let stage = |index: usize| mocks[index].clone();
    let pipeline = Pipeline::new(&php_array![
        stage(0),
        stage(1),
        Pipeline::new(&php_array![stage(2), stage(3)])?,
        php_array![stage(4), stage(5)],
        Pipeline::new(&php_array![stage(6)])?,
        php_array![stage(7)],
    ])?;
    assert_eq!(stages(&pipeline), PhpArray::list(mocks));
    Ok(())
}

#[test]
fn testRejectNamedArguments() {
    assert_invalid_argument(
        Pipeline::new(&php_array![0 => stub(STAGE), "foo" => stub(STAGE)]),
        "Named arguments are not supported for pipelines",
    );
}
