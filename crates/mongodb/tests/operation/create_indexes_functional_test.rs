//! Upstream: mongodb/mongodb tests/Operation/CreateIndexesFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::operation::CreateIndexes;

use crate::support::*;

/// The sparse, unique and TTL flags of the index `name`.
#[track_caller]
fn assert_flags(fixture: &Functional, name: &str, flags: [bool; 3]) {
    let info = fixture.assert_index_exists(name);
    assert_eq!(
        flags,
        [info.is_sparse(), info.is_unique(), info.is_ttl()],
        "{name}"
    );
}

#[test]
fn testCreateSparseUniqueIndex() {
    let Some(fixture) = functional("CreateIndexesFunctionalTest.testCreateSparseUniqueIndex")
    else {
        return;
    };
    let names = fixture.create_indexes(vec![
        php_array!["key" => php_array!["x" => 1_i64], "sparse" => true, "unique" => true],
    ]);
    assert_eq!("x_1", names[0]);
    assert_flags(&fixture, "x_1", [true, true, false]);
}

#[test]
fn testCreateCompoundIndex() {
    let Some(fixture) = functional("CreateIndexesFunctionalTest.testCreateCompoundIndex") else {
        return;
    };
    let names = fixture.create_indexes(vec![
        php_array!["key" => php_array!["y" => -1_i64, "z" => 1_i64]],
    ]);
    assert_eq!("y_-1_z_1", names[0]);
    assert_flags(&fixture, "y_-1_z_1", [false, false, false]);
}

#[test]
fn testCreateGeospatialIndex() {
    let Some(fixture) = functional("CreateIndexesFunctionalTest.testCreateGeospatialIndex") else {
        return;
    };
    let names = fixture.create_indexes(vec![
        php_array!["key" => php_array!["g" => "2dsphere", "z" => 1_i64]],
    ]);
    assert_eq!("g_2dsphere_z_1", names[0]);
    assert_flags(&fixture, "g_2dsphere_z_1", [false, false, false]);
}

#[test]
fn testCreateTTLIndex() {
    let Some(fixture) = functional("CreateIndexesFunctionalTest.testCreateTTLIndex") else {
        return;
    };
    let names = fixture.create_indexes(vec![
        php_array!["key" => php_array!["t" => 1_i64], "expireAfterSeconds" => 0_i64, "name" => "my_ttl"],
    ]);
    assert_eq!("my_ttl", names[0]);
    assert_flags(&fixture, "my_ttl", [false, false, true]);
}

#[test]
fn testCreateIndexes() {
    let casts: [fn(PhpArray) -> Value; 4] = [Value::Array, object, bson_document, document];
    for (index, cast) in casts.into_iter().enumerate() {
        let Some(fixture) = functional(&format!(
            "CreateIndexesFunctionalTest.testCreateIndexes{index}"
        )) else {
            return;
        };
        let names = fixture.create_indexes(vec![
            php_array!["key" => cast(php_array!["x" => 1_i64]), "sparse" => true, "unique" => true],
            php_array!["key" => cast(php_array!["y" => -1_i64, "z" => 1_i64])],
            php_array!["key" => cast(php_array!["g" => "2dsphere", "z" => 1_i64])],
            php_array!["key" => cast(php_array!["t" => 1_i64]), "expireAfterSeconds" => 0_i64, "name" => "my_ttl"],
        ]);
        assert_eq!(vec!["x_1", "y_-1_z_1", "g_2dsphere_z_1", "my_ttl"], names);
        assert_flags(&fixture, "x_1", [true, true, false]);
        assert_flags(&fixture, "y_-1_z_1", [false, false, false]);
        assert_flags(&fixture, "g_2dsphere_z_1", [false, false, false]);
        assert_flags(&fixture, "my_ttl", [false, false, true]);
    }
}

#[test]
fn testCreateConflictingIndexesWithCommand() {
    let Some(fixture) =
        functional("CreateIndexesFunctionalTest.testCreateConflictingIndexesWithCommand")
    else {
        return;
    };
    let indexes = PhpArray::list([
        Value::Array(
            php_array!["key" => php_array!["x" => 1_i64], "sparse" => true, "unique" => false],
        ),
        Value::Array(
            php_array!["key" => php_array!["x" => 1_i64], "sparse" => false, "unique" => true],
        ),
    ]);
    let operation = CreateIndexes::new(
        &fixture.database,
        &fixture.collection,
        &indexes,
        &PhpArray::new(),
    )
    .unwrap();
    expect_exception(
        operation.execute(&fixture.manager),
        "MongoDB\\Driver\\Exception\\RuntimeException",
    );
}

#[test]
fn testSessionOption() {
    session_option(
        "CreateIndexesFunctionalTest::testSessionOption",
        |f, options| {
            CreateIndexes::new(
                &f.database,
                &f.collection,
                &ja("[{'key': {'x': 1}}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsOmitted() {
    default_write_concern_is_omitted(
        "CreateIndexesFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            CreateIndexes::new(
                &f.database,
                &f.collection,
                &ja("[{'key': {'x': 1}}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testCommitQuorumOption() {
    let Some(fixture) = functional("CreateIndexesFunctionalTest::testCommitQuorumOption") else {
        return;
    };
    let commands = observe(|| {
        CreateIndexes::new(
            &fixture.database,
            &fixture.collection,
            &ja("[{'key': {'x': 1}}]"),
            &php_array!["commitQuorum" => "majority"],
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
    });
    assert!(commands.last().unwrap().at("commitQuorum").is_some());
}
