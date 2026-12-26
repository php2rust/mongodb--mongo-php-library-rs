//! Upstream: mongodb/mongodb tests/Operation/AggregateFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::model::ResultCursor;
use php2rs_mongodb_mongodb::operation::Aggregate;

use crate::fixtures::test_document_codec;
use crate::support::*;

#[test]
fn testSessionOption() {
    session_option(
        "AggregateFunctionalTest::testSessionOption",
        |f, options| {
            Aggregate::new(
                &f.database,
                Some(&f.collection),
                &ja("[{'$match': {'x': 1}}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultReadConcernIsOmitted() {
    default_read_concern_is_omitted(
        "AggregateFunctionalTest::testDefaultReadConcernIsOmitted",
        |f, options| {
            Aggregate::new(
                &f.database,
                Some(&f.collection),
                &ja("[{'$match': {'x': 1}}]"),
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
        "AggregateFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            Aggregate::new(
                &f.database,
                Some(&f.collection),
                &ja("[{'$out': 'aggregate_default_write_concern_out'}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testBypassDocumentValidationSetWhenTrue() {
    bypass_document_validation(
        "AggregateFunctionalTest::testBypassDocumentValidationSetWhenTrue",
        true,
        |f, options| {
            Aggregate::new(
                &f.database,
                Some(&f.collection),
                &ja("[{'$match': {'x': 1}}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testBypassDocumentValidationUnsetWhenFalse() {
    bypass_document_validation(
        "AggregateFunctionalTest::testBypassDocumentValidationUnsetWhenFalse",
        false,
        |f, options| {
            Aggregate::new(
                &f.database,
                Some(&f.collection),
                &ja("[{'$match': {'x': 1}}]"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

/// `Aggregate` on the collection of `fixture`.
fn aggregate(
    fixture: &Functional,
    pipeline: &str,
    options: &PhpArray,
) -> Result<ResultCursor, Thrown> {
    Aggregate::new(
        &fixture.database,
        Some(&fixture.collection),
        &ja(pipeline),
        options,
    )?
    .execute(&fixture.manager)
}

#[test]
fn testAllowDiskUseIsOmittedByDefault() {
    let Some(fixture) = functional("AggregateFunctionalTest::testAllowDiskUseIsOmittedByDefault")
    else {
        return;
    };
    let commands = observe(|| {
        aggregate(&fixture, "[{'$match': {'x': 1}}]", &PhpArray::new()).unwrap();
    });
    assert!(commands[0].at("allowDiskUse").is_none());
}

#[test]
fn testBatchSizeIsIgnoredIfPipelineIncludesOutStage() {
    let Some(fixture) =
        functional("AggregateFunctionalTest::testBatchSizeIsIgnoredIfPipelineIncludesOutStage")
    else {
        return;
    };
    let commands = observe(|| {
        aggregate(
            &fixture,
            "[{'$out': 'aggregate_batch_size_out'}]",
            &php_array!["batchSize" => 0_i64],
        )
        .unwrap();
    });
    assert_equals(
        &std_class(),
        &commands.last().unwrap().at("cursor").unwrap(),
    );
    fixture.drop_collection("aggregate_batch_size_out");
}

#[test]
fn testCurrentOpCommand() {
    let Some(fixture) = functional("AggregateFunctionalTest::testCurrentOpCommand") else {
        return;
    };
    let pipeline = PhpArray::list([object(php_array!["$currentOp" => std_class()])]);
    let commands = observe(|| {
        Aggregate::new("admin", None, &pipeline, &PhpArray::new())
            .unwrap()
            .execute(&fixture.manager)
            .unwrap();
    });
    assert!(same(&Value::Int(1), &commands[0].at("aggregate").unwrap()));
}

#[test]
fn testEmptyPipelineReturnsAllDocuments() {
    let Some(fixture) = functional("AggregateFunctionalTest::testEmptyPipelineReturnsAllDocuments")
    else {
        return;
    };
    fixture.create_test_objects(3);
    let documents = aggregate(&fixture, "[]", &PhpArray::new())
        .unwrap()
        .to_array()
        .unwrap();
    assert_equals(
        &jo(
            "[{'_id': 1, 'x': {'foo': 'bar'}}, {'_id': 2, 'x': {'foo': 'bar'}}, {'_id': 3, 'x': {'foo': 'bar'}}]",
        ),
        &Value::Array(PhpArray::list(documents)),
    );
}

#[test]
fn testUnrecognizedPipelineState() {
    let Some(fixture) = functional("AggregateFunctionalTest::testUnrecognizedPipelineState") else {
        return;
    };
    expect_exception(
        aggregate(&fixture, "[{'$foo': 1}]", &PhpArray::new()),
        "MongoDB\\Driver\\Exception\\RuntimeException",
    );
}

/// Makes the value of a type map from the fields.
type Cast = fn(PhpArray) -> Value;

#[test]
fn testTypeMapOption() {
    let Some(fixture) = functional("AggregateFunctionalTest::testTypeMapOption") else {
        return;
    };
    fixture.create_test_objects(3);
    let bar = || php_array!["foo" => "bar"];
    let cases: [(Value, Cast, Cast); 5] = [
        (Value::Null, object, object),
        (
            j("{'root': 'array', 'document': 'array'}"),
            Value::Array,
            Value::Array,
        ),
        (
            j("{'root': 'object', 'document': 'array'}"),
            object,
            Value::Array,
        ),
        (
            j("{'root': 'array', 'document': 'stdClass'}"),
            Value::Array,
            object,
        ),
        (
            j("{'root': 'array', 'document': 'stdClass', 'fieldPaths': {'x': 'array'}}"),
            Value::Array,
            Value::Array,
        ),
    ];
    for (type_map, root, x) in cases {
        let documents = aggregate(
            &fixture,
            "[{'$match': {'_id': {'$ne': 2}}}]",
            &php_array!["typeMap" => type_map],
        )
        .unwrap()
        .to_array()
        .unwrap();
        let expected = [1_i64, 3].map(|id| root(php_array!["_id" => id, "x" => x(bar())]));
        assert_equals(
            &Value::Array(PhpArray::list(expected)),
            &Value::Array(PhpArray::list(documents)),
        );
    }
}

/// Upstream has the `explain` option of the operation.
#[test]
fn testExplainOption() {
    let Some(fixture) = functional("AggregateFunctionalTest::testExplainOption") else {
        return;
    };
    fixture.create_test_objects(3);
    let documents = aggregate(
        &fixture,
        "[{'$match': {'_id': {'$ne': 2}}}]",
        &ja("{'explain': true, 'typeMap': {'root': 'array'}}"),
    )
    .unwrap()
    .to_array()
    .unwrap();
    let [document] = documents.as_slice() else {
        panic!("{documents:?}")
    };
    assert!(get(document, "stages").is_some() || get(document, "queryPlanner").is_some());
}

#[test]
fn testExplainOptionWithWriteConcern() {
    let Some(fixture) = functional("AggregateFunctionalTest::testExplainOptionWithWriteConcern")
    else {
        return;
    };
    fixture.create_test_objects(3);
    let output = "aggregate_explain_out";
    fixture.drop_collection(output);
    let commands = observe(|| {
        let documents = aggregate(
            &fixture,
            &format!("[{{'$match': {{'_id': {{'$ne': 2}}}}}}, {{'$out': '{output}'}}]"),
            &php_array!["explain" => true, "writeConcern" => write_concern()],
        )
        .unwrap()
        .to_array()
        .unwrap();
        assert_eq!(1, documents.len());
        assert!(get(&documents[0], "stages").is_some());
    });
    assert!(commands.last().unwrap().at("writeConcern").is_none());
    fixture.assert_collection_exists(output, false);
}

#[test]
fn testWriteConcernErrorIsReportedForWriteStage() {
    let Some(fixture) =
        functional("AggregateFunctionalTest::testWriteConcernErrorIsReportedForWriteStage")
    else {
        return;
    };
    let _lock = fail_point_lock();
    fixture.create_test_objects(3);
    // `provideWriteStages()`.
    for stage in [
        "{'$out': 'aggregate_write_concern_out'}",
        "{'$merge': {'into': 'aggregate_write_concern_merge'}}",
    ] {
        fixture.fail_command(
            &j("{'times': 1}"),
            &ja("{'failCommands': ['aggregate'], 'writeConcernError': {'code': 79, 'codeName': 'UnknownReplWriteConcern', 'errmsg': 'unknown write concern'}}"),
        );
        let thrown = expect_exception(
            aggregate(
                &fixture,
                &format!("[{{'$match': {{'_id': {{'$gt': 1}}}}}}, {stage}]"),
                &php_array!["readPreference" => read_preference()],
            ),
            "MongoDB\\Driver\\Exception\\CommandException",
        );
        assert_eq!(79, thrown.code);
    }
    fixture.disable_fail_point();
}

#[test]
fn testReadPreferenceWithinTransaction() {
    read_in_transaction(
        "AggregateFunctionalTest::testReadPreferenceWithinTransaction",
        |fixture, options| aggregate(fixture, "[{'$match': {'_id': {'$lt': 3}}}]", options),
    );
}

#[test]
fn testCodecOption() {
    let Some(fixture) = functional("AggregateFunctionalTest::testCodecOption") else {
        return;
    };
    fixture.create_test_objects(3);
    let documents = aggregate(
        &fixture,
        "[{'$match': {'_id': {'$gt': 1}}}]",
        &php_array!["codec" => test_document_codec()],
    )
    .unwrap()
    .to_array()
    .unwrap();
    assert_decoded(&[2, 3], &documents);
}
