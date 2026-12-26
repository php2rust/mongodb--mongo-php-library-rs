//! Upstream: mongodb/mongodb tests/Operation/UpdateFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::UpdateResult;
use php2rs_mongodb_mongodb::operation::Update;

use crate::support::*;

fn doc(id: i64, x: i64) -> Value {
    Value::Array(php_array!["_id" => id, "x" => x])
}

fn update(
    fixture: &Functional,
    filter: PhpArray,
    update: PhpArray,
    options: &PhpArray,
) -> UpdateResult {
    Update::new(
        &fixture.database,
        &fixture.collection,
        &Value::Array(filter),
        &Value::Array(update),
        options,
    )
    .unwrap()
    .execute(&fixture.manager)
    .unwrap()
}

fn inc_x() -> PhpArray {
    php_array!["$inc" => php_array!["x" => 1_i64]]
}

fn gt1() -> PhpArray {
    php_array!["_id" => php_array!["$gt" => 1_i64]]
}

#[test]
fn testUpdateOne() {
    let Some(fixture) = functional("UpdateFunctionalTest.testUpdateOne") else {
        return;
    };
    fixture.create_fixtures(3);
    let result = update(&fixture, gt1(), inc_x(), &PhpArray::new());
    assert_eq!(1, result.matched_count().unwrap());
    assert_eq!(1, result.modified_count().unwrap());
    assert_eq!(0, result.upserted_count().unwrap());
    assert!(result.upserted_id().unwrap().is_null());
    assert_same_documents(&[doc(1, 11), doc(2, 23), doc(3, 33)], &fixture.find());
}

#[test]
fn testUpdateMany() {
    let Some(fixture) = functional("UpdateFunctionalTest.testUpdateMany") else {
        return;
    };
    fixture.create_fixtures(3);
    let result = update(&fixture, gt1(), inc_x(), &php_array!["multi" => true]);
    assert_eq!(2, result.matched_count().unwrap());
    assert_eq!(2, result.modified_count().unwrap());
    assert_eq!(0, result.upserted_count().unwrap());
    assert!(result.upserted_id().unwrap().is_null());
    assert_same_documents(&[doc(1, 11), doc(2, 23), doc(3, 34)], &fixture.find());
}

#[test]
fn testUpdateManyWithExistingId() {
    let Some(fixture) = functional("UpdateFunctionalTest.testUpdateManyWithExistingId") else {
        return;
    };
    fixture.create_fixtures(3);
    let result = update(
        &fixture,
        php_array!["_id" => 5_i64],
        php_array!["$set" => php_array!["x" => 55_i64]],
        &php_array!["upsert" => true],
    );
    assert_eq!(0, result.matched_count().unwrap());
    assert_eq!(0, result.modified_count().unwrap());
    assert_eq!(1, result.upserted_count().unwrap());
    assert!(same(&Value::Int(5), &result.upserted_id().unwrap()));
    assert_same_documents(
        &[doc(1, 11), doc(2, 22), doc(3, 33), doc(5, 55)],
        &fixture.find(),
    );
}

#[test]
fn testUpdateManyWithGeneratedId() {
    let Some(fixture) = functional("UpdateFunctionalTest.testUpdateManyWithGeneratedId") else {
        return;
    };
    fixture.create_fixtures(3);
    let result = update(
        &fixture,
        php_array!["x" => 66_i64],
        php_array!["$set" => php_array!["x" => 66_i64]],
        &php_array!["upsert" => true],
    );
    assert_eq!(0, result.matched_count().unwrap());
    assert_eq!(0, result.modified_count().unwrap());
    assert_eq!(1, result.upserted_count().unwrap());
    let id = result.upserted_id().unwrap();
    assert_instance_of(OBJECT_ID, &id);
    let expected = [
        doc(1, 11),
        doc(2, 22),
        doc(3, 33),
        Value::Array(php_array!["_id" => id, "x" => 66_i64]),
    ];
    assert_same_documents(&expected, &fixture.find());
}

fn unacknowledged_update(test: &str) -> Option<UpdateResult> {
    let fixture = functional(test)?;
    Some(update(
        &fixture,
        php_array!["_id" => 1_i64],
        php_array!["$set" => php_array!["x" => 1_i64]],
        &unacknowledged(),
    ))
}

#[test]
fn testUnacknowledgedWriteConcern() {
    if let Some(result) =
        unacknowledged_update("UpdateFunctionalTest.testUnacknowledgedWriteConcern")
    {
        assert!(!result.is_acknowledged());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesMatchedCount() {
    if let Some(result) = unacknowledged_update(
        "UpdateFunctionalTest.testUnacknowledgedWriteConcernAccessesMatchedCount",
    ) {
        assert_unacknowledged(result.matched_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesModifiedCount() {
    if let Some(result) = unacknowledged_update(
        "UpdateFunctionalTest.testUnacknowledgedWriteConcernAccessesModifiedCount",
    ) {
        assert_unacknowledged(result.modified_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesUpsertedCount() {
    if let Some(result) = unacknowledged_update(
        "UpdateFunctionalTest.testUnacknowledgedWriteConcernAccessesUpsertedCount",
    ) {
        assert_unacknowledged(result.upserted_count());
    }
}

#[test]
fn testUnacknowledgedWriteConcernAccessesUpsertedId() {
    if let Some(result) = unacknowledged_update(
        "UpdateFunctionalTest.testUnacknowledgedWriteConcernAccessesUpsertedId",
    ) {
        assert_unacknowledged(result.upserted_id());
    }
}

#[test]
fn testSessionOption() {
    session_option("UpdateFunctionalTest::testSessionOption", |f, options| {
        Update::new(
            &f.database,
            &f.collection,
            &j("{'_id': 1}"),
            &j("{'$inc': {'x': 1}}"),
            options,
        )?
        .execute(&f.manager)?;
        Ok(())
    });
}

#[test]
fn testBypassDocumentValidationSetWhenTrue() {
    bypass_document_validation(
        "UpdateFunctionalTest::testBypassDocumentValidationSetWhenTrue",
        true,
        |f, options| {
            Update::new(
                &f.database,
                &f.collection,
                &j("{'_id': 1}"),
                &j("{'$inc': {'x': 1}}"),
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
        "UpdateFunctionalTest::testBypassDocumentValidationUnsetWhenFalse",
        false,
        |f, options| {
            Update::new(
                &f.database,
                &f.collection,
                &j("{'_id': 1}"),
                &j("{'$inc': {'x': 1}}"),
                options,
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testFilterDocuments() {
    filter_documents_are_sent(
        "UpdateFunctionalTest::testFilterDocuments",
        "updates.0.q",
        |f, filter| {
            Update::new(
                &f.database,
                &f.collection,
                filter,
                &j("{'$set': {'x': 1}}"),
                &PhpArray::new(),
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}

#[test]
fn testUpdateDocuments() {
    let mut documents = update_and_replacement_documents();
    // `provideReplacementDocumentLikePipeline()`: libmongoc sends an array.
    documents.push((jo("{'0': {'$set': {'x': 1}}}"), jo("[{'$set': {'x': 1}}]")));
    documents_are_sent(
        "UpdateFunctionalTest::testUpdateDocuments",
        "updates.0.u",
        &documents,
        |f, update| {
            Update::new(
                &f.database,
                &f.collection,
                &j("{'x': 1}"),
                update,
                &PhpArray::new(),
            )?
            .execute(&f.manager)?;
            Ok(())
        },
    );
}
