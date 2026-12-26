//! Upstream: mongodb/mongodb tests/Operation/FindAndModifyFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::driver::{Manager, WriteConcern};
use php2rs_mongodb_mongodb::operation::FindAndModify;

use crate::fixtures::test_document_codec;
use crate::support::*;

#[test]
fn testSessionOption() {
    session_option(
        "FindAndModifyFunctionalTest::testSessionOption",
        |f, options| {
            FindAndModify::new(
                &f.database,
                &f.collection,
                &with(options, "remove", Value::Bool(true)),
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testDefaultWriteConcernIsOmitted() {
    default_write_concern_is_omitted(
        "FindAndModifyFunctionalTest::testDefaultWriteConcernIsOmitted",
        |f, options| {
            FindAndModify::new(
                &f.database,
                &f.collection,
                &with(options, "remove", Value::Bool(true)),
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testBypassDocumentValidationSetWhenTrue() {
    bypass_document_validation(
        "FindAndModifyFunctionalTest::testBypassDocumentValidationSetWhenTrue",
        true,
        |f, options| {
            FindAndModify::new(
                &f.database,
                &f.collection,
                &with(options, "remove", Value::Bool(true)),
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testBypassDocumentValidationUnsetWhenFalse() {
    bypass_document_validation(
        "FindAndModifyFunctionalTest::testBypassDocumentValidationUnsetWhenFalse",
        false,
        |f, options| {
            FindAndModify::new(
                &f.database,
                &f.collection,
                &with(options, "remove", Value::Bool(true)),
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

/// `FindAndModify` on the collection of `fixture`.
fn find_and_modify(fixture: &Functional, options: &PhpArray) -> Result<Value, Thrown> {
    FindAndModify::new(&fixture.database, &fixture.collection, options)?.execute(&fixture.manager)
}

#[test]
fn testQueryDocuments() {
    // `provideQueryDocuments()` has the values of `provideFilterDocuments()`.
    filter_documents_are_sent(
        "FindAndModifyFunctionalTest::testQueryDocuments",
        "query",
        |f, query| {
            let options = php_array!["query" => query.clone(), "remove" => true];
            find_and_modify(f, &options).map(drop)
        },
    );
}

#[test]
fn testUpdateDocuments() {
    let mut documents = update_and_replacement_documents();
    // `provideReplacementDocumentLikePipeline()`.
    let like_pipeline = jo("{'0': {'$set': {'x': 1}}}");
    documents.push((like_pipeline.clone(), like_pipeline));
    documents_are_sent(
        "FindAndModifyFunctionalTest::testUpdateDocuments",
        "update",
        &documents,
        |f, update| {
            let options = php_array!["query" => j("{'x': 1}"), "update" => update.clone()];
            find_and_modify(f, &options).map(drop)
        },
    );
}

#[test]
fn testManagerReadConcernIsOmitted() {
    let test = "FindAndModifyFunctionalTest::testManagerReadConcernIsOmitted";
    let Some(fixture) = functional(test) else {
        return;
    };
    let options = php_array!["readConcernLevel" => "majority"];
    let manager = Manager::new(Some(&uri().unwrap()), &options).unwrap();
    let fixture = Functional { manager, ..fixture };
    let commands = observe(|| {
        find_and_modify(&fixture, &ja("{'remove': true}")).unwrap();
    });
    assert!(commands.last().unwrap().at("readConcern").is_none());
}

#[test]
fn testFindAndModifyReportedWriteConcernError() {
    let test = "FindAndModifyFunctionalTest::testFindAndModifyReportedWriteConcernError";
    let Some(fixture) = functional(test) else {
        return;
    };
    let write_concern = WriteConcern::new(&Value::Int(50), None, None).unwrap();
    let options = php_array!["remove" => true, "writeConcern" => write_concern.object()];
    let thrown = expect_exception_message(
        find_and_modify(&fixture, &options),
        "MongoDB\\Driver\\Exception\\CommandException",
        "Write Concern error:",
    );
    // UnsatisfiableWriteConcern
    assert_eq!(100, thrown.code);
}

#[test]
fn testTypeMapOption() {
    let Some(fixture) = functional("FindAndModifyFunctionalTest::testTypeMapOption") else {
        return;
    };
    let bson = "MongoDB\\\\Model\\\\BSONDocument";
    let array = j("{'_id': 1, 'x': {'foo': 'bar'}}");
    let bar = |x: Value| php_array!["_id" => 1_i64, "x" => x];
    let x = "{'foo': 'bar'}";
    for (type_map, expected) in [
        (Value::Null, object(bar(jo(x)))),
        (j("{'root': 'array', 'document': 'array'}"), array.clone()),
        (
            j("{'root': 'object', 'document': 'array'}"),
            object(bar(j(x))),
        ),
        (
            j("{'root': 'array', 'document': 'stdClass'}"),
            Value::Array(bar(jo(x))),
        ),
        (
            j(&format!("{{'root': '{bson}', 'document': 'object'}}")),
            bson_document(bar(jo(x))),
        ),
        (
            j("{'root': 'array', 'document': 'stdClass', 'fieldPaths': {'x': 'array'}}"),
            array,
        ),
    ] {
        fixture.create_test_objects(1);
        let options = php_array!["remove" => true, "typeMap" => type_map];
        assert_equals(&expected, &find_and_modify(&fixture, &options).unwrap());
    }
}

/// The decoded document 1, or `null` without documents.
#[track_caller]
fn with_codec(test: &str, has_document: bool, options: &str) {
    let Some(fixture) = functional(test) else {
        return;
    };
    if has_document {
        fixture.create_test_objects(1);
    }
    let options = with(&ja(options), "codec", test_document_codec());
    let result = find_and_modify(&fixture, &options).unwrap();
    if has_document {
        assert_decoded(&[1], &[result]);
    } else {
        assert!(matches!(result, Value::Null), "{result:?}");
    }
}

#[test]
fn testFindOneAndDeleteWithCodec() {
    with_codec(
        "FindAndModifyFunctionalTest::testFindOneAndDeleteWithCodec",
        true,
        "{'remove': true}",
    );
}

#[test]
fn testFindOneAndDeleteNothingWithCodec() {
    with_codec(
        "FindAndModifyFunctionalTest::testFindOneAndDeleteNothingWithCodec",
        false,
        "{'remove': true}",
    );
}

#[test]
fn testFindOneAndUpdateWithCodec() {
    with_codec(
        "FindAndModifyFunctionalTest::testFindOneAndUpdateWithCodec",
        true,
        "{'update': {'$set': {'x.foo': 'baz'}}}",
    );
}

#[test]
fn testFindOneAndUpdateNothingWithCodec() {
    with_codec(
        "FindAndModifyFunctionalTest::testFindOneAndUpdateNothingWithCodec",
        false,
        "{'update': {'$set': {'x.foo': 'baz'}}}",
    );
}

#[test]
fn testFindOneAndReplaceWithCodec() {
    with_codec(
        "FindAndModifyFunctionalTest::testFindOneAndReplaceWithCodec",
        true,
        "{'update': {'_id': 1}}",
    );
}

#[test]
fn testFindOneAndReplaceNothingWithCodec() {
    with_codec(
        "FindAndModifyFunctionalTest::testFindOneAndReplaceNothingWithCodec",
        false,
        "{'update': {'_id': 1}}",
    );
}
