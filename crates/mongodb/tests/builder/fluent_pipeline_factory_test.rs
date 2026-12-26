//! Upstream: mongodb/mongodb tests/Builder/FluentPipelineFactoryTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_mongodb_mongodb::builder::{BuilderEncoder, FluentPipelineFactory, Sort, query};
use php2rs_mongodb_mongodb::codec::Encoder;

use crate::builder::support::{canonical, decode};

#[test]
fn testFluentPipelineFactory() -> Result<(), Thrown> {
    let pipeline = FluentPipelineFactory::new()
        .r#match(php_array!["x" => query::eq(1)?])?
        .project(php_array!["_id" => false, "x" => true])?
        .sort(php_array!["x" => Sort::Asc])?
        .pipeline()?;
    let expected = r#"
        [
            {"$match": {"x": {"$eq": {"$numberInt":  "1"}}}},
            {"$project": {"_id": false, "x": true}},
            {"$sort": {"x": {"$numberInt":  "1"}}}
        ]
    "#;
    assert_eq!(
        canonical(BuilderEncoder::new().encode(&pipeline)?)?,
        decode(expected)
    );
    Ok(())
}
