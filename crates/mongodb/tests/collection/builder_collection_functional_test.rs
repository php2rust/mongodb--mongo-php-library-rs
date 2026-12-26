//! Upstream: mongodb/mongodb tests/Collection/BuilderCollectionFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_mongodb_mongodb::Collection;
use php2rs_mongodb_mongodb::builder::{
    Optional, Pipeline, Update, UpdatePipeline, expression, query, stage, update,
};

use crate::support::*;

/// `setUp()`: the documents `{x: 1}`, `{x: 2}` and `{x: 2}`.
fn set_up(test: &str) -> Option<Collection> {
    let collection = functional(&format!("BuilderCollectionFunctionalTest::{test}"))?.collection();
    let documents = ja("[{'x': 1}, {'x': 2}, {'x': 2}]");
    collection
        .insert_many(&documents, &PhpArray::new())
        .unwrap();
    Some(collection)
}

/// `Query::query(x: $query)`.
fn x(query: Value) -> Value {
    query::query(php_array!["x" => query]).unwrap()
}

fn gt1() -> Value {
    x(query::gt(1_i64).unwrap())
}

fn lt2() -> Value {
    x(query::lt(2_i64).unwrap())
}

fn eq(value: i64) -> Value {
    x(query::eq(value).unwrap())
}

/// `Update::set(x: 3)`.
fn set_x3() -> Value {
    update::set(php_array!["x" => 3_i64]).unwrap()
}

/// `new UpdatePipeline(Stage::set(x: 3))`.
fn pipeline_x3() -> Value {
    let stage = stage::set(php_array!["x" => 3_i64]).unwrap();
    UpdatePipeline::new(&PhpArray::list([stage])).unwrap()
}

/// `[[$name => [...$arguments]]]`.
fn operation(name: &str, arguments: impl IntoIterator<Item = Value>) -> PhpArray {
    let arguments = Value::Array(PhpArray::list(arguments));
    PhpArray::list([Value::Array(PhpArray::from_iter([(name, arguments)]))])
}

fn none() -> PhpArray {
    PhpArray::new()
}

#[track_caller]
fn assert_x(expected: i64, document: &Value) {
    assert_equals(&Value::Int(expected), &at(document, "x"));
}

/// `$this->collection->findOne(Query::query(x: Query::eq(3)))`.
#[track_caller]
fn assert_one_x3(collection: &Collection) {
    assert_x(3, &collection.find_one(&eq(3), &none()).unwrap());
}

/// The documents with `x` = 3: two.
#[track_caller]
fn assert_two_x3(collection: &Collection) -> Vec<Value> {
    let documents = find(collection, &eq(3));
    assert_eq!(2, documents.len());
    assert_x(3, &documents[0]);
    documents
}

fn find(collection: &Collection, filter: &Value) -> Vec<Value> {
    let cursor = collection.find(filter, &none()).unwrap();
    cursor.to_array().unwrap()
}

/// Both values of `$pipelineAsArray`: the stages in an array, and in a
/// `Pipeline`.
#[test]
fn testAggregate() {
    let Some(collection) = set_up("testAggregate") else {
        return;
    };
    let documents = ja("[{'x': 10}, {'x': 10}, {'x': 10}]");
    collection.insert_many(&documents, &none()).unwrap();
    let stages = PhpArray::list([stage::bucket_auto(
        expression::int_field_path("x").unwrap(),
        2,
        Optional::Undefined,
        Optional::Undefined,
    )
    .unwrap()]);
    let pipeline = Pipeline::new(&stages).unwrap();
    for cursor in [
        collection.aggregate(&stages, &none()),
        collection.aggregate(&pipeline, &none()),
    ] {
        assert_eq!(2, cursor.unwrap().to_array().unwrap().len());
    }
}

#[test]
fn testBulkWriteDeleteMany() {
    let Some(collection) = set_up("testBulkWriteDeleteMany") else {
        return;
    };
    let result = collection
        .bulk_write(&operation("deleteMany", [gt1()]), &none())
        .unwrap();
    assert_eq!(2, result.deleted_count().unwrap());
}

#[test]
fn testBulkWriteDeleteOne() {
    let Some(collection) = set_up("testBulkWriteDeleteOne") else {
        return;
    };
    let result = collection
        .bulk_write(&operation("deleteOne", [eq(1)]), &none())
        .unwrap();
    assert_eq!(1, result.deleted_count().unwrap());
}

#[test]
fn testBulkWriteReplaceOne() {
    let Some(collection) = set_up("testBulkWriteReplaceOne") else {
        return;
    };
    let result = collection
        .bulk_write(&operation("replaceOne", [eq(1), j("{'x': 3}")]), &none())
        .unwrap();
    assert_eq!(1, result.modified_count().unwrap());
    assert_one_x3(&collection);
}

#[test]
fn testBulkWriteUpdateMany() {
    let Some(collection) = set_up("testBulkWriteUpdateMany") else {
        return;
    };
    let result = collection
        .bulk_write(&operation("updateMany", [gt1(), set_x3()]), &none())
        .unwrap();
    assert_eq!(2, result.modified_count().unwrap());
    assert_two_x3(&collection);
}

#[test]
fn testBulkWriteUpdateOne() {
    let Some(collection) = set_up("testBulkWriteUpdateOne") else {
        return;
    };
    let result = collection
        .bulk_write(&operation("updateOne", [eq(1), set_x3()]), &none())
        .unwrap();
    assert_eq!(1, result.modified_count().unwrap());
    assert_one_x3(&collection);
}

#[test]
fn testCountDocuments() {
    if let Some(collection) = set_up("testCountDocuments") {
        assert_eq!(2, collection.count_documents(&gt1(), &none()).unwrap());
    }
}

#[test]
fn testDeleteMany() {
    if let Some(collection) = set_up("testDeleteMany") {
        let result = collection.delete_many(&gt1(), &none()).unwrap();
        assert_eq!(2, result.deleted_count().unwrap());
    }
}

#[test]
fn testDeleteOne() {
    if let Some(collection) = set_up("testDeleteOne") {
        let result = collection.delete_one(&gt1(), &none()).unwrap();
        assert_eq!(1, result.deleted_count().unwrap());
    }
}

#[test]
fn testDistinct() {
    if let Some(collection) = set_up("testDistinct") {
        let values = collection.distinct("x", &gt1(), &none()).unwrap();
        assert_equals(&j("[2]"), &Value::Array(values));
    }
}

#[test]
fn testFind() {
    if let Some(collection) = set_up("testFind") {
        let documents = find(&collection, &gt1());
        assert_eq!(2, documents.len());
        assert_x(2, &documents[0]);
    }
}

#[test]
fn testFindOne() {
    if let Some(collection) = set_up("testFindOne") {
        assert_x(1, &collection.find_one(&eq(1), &none()).unwrap());
    }
}

#[test]
fn testFindOneAndDelete() {
    if let Some(collection) = set_up("testFindOneAndDelete") {
        assert_x(1, &collection.find_one_and_delete(&eq(1), &none()).unwrap());
        assert_eq!(2, find(&collection, &j("[]")).len());
    }
}

#[test]
fn testFindOneAndReplace() {
    let Some(collection) = set_up("testFindOneAndReplace") else {
        return;
    };
    collection.insert_one(&j("{'x': 1}"), &none()).unwrap();
    let document = collection
        .find_one_and_replace(&lt2(), &j("{'x': 3}"), &none())
        .unwrap();
    assert_x(1, &document);
    assert_one_x3(&collection);
}

/// `findOneAndUpdate()` of the document with `x` < 2 to `x` = 3.
fn find_one_and_update(test: &str, update: &Value) {
    if let Some(collection) = set_up(test) {
        let document = collection
            .find_one_and_update(&lt2(), update, &none())
            .unwrap();
        assert_x(1, &document);
        assert_one_x3(&collection);
    }
}

#[test]
fn testFindOneAndUpdate() {
    find_one_and_update("testFindOneAndUpdate", &set_x3());
}

#[test]
fn testFindOneAndUpdateWithPipelineUpdate() {
    find_one_and_update("testFindOneAndUpdateWithPipelineUpdate", &pipeline_x3());
}

#[test]
fn testReplaceOne() {
    let Some(collection) = set_up("testReplaceOne") else {
        return;
    };
    collection.insert_one(&j("{'x': 1}"), &none()).unwrap();
    let result = collection
        .replace_one(&lt2(), &j("{'x': 3}"), &none())
        .unwrap();
    assert_eq!(1, result.modified_count().unwrap());
    assert_one_x3(&collection);
}

#[test]
fn testUpdateOne() {
    let Some(collection) = set_up("testUpdateOne") else {
        return;
    };
    collection.insert_one(&j("{'x': 1}"), &none()).unwrap();
    let result = collection.update_one(&lt2(), &set_x3(), &none()).unwrap();
    assert_eq!(1, result.modified_count().unwrap());
    assert_one_x3(&collection);
}

#[test]
fn testUpdateWithPipeline() {
    if let Some(collection) = set_up("testUpdateWithPipeline") {
        let result = collection
            .update_one(&lt2(), &pipeline_x3(), &none())
            .unwrap();
        assert_eq!(1, result.modified_count().unwrap());
    }
}

#[test]
fn testUpdateMany() {
    let Some(collection) = set_up("testUpdateMany") else {
        return;
    };
    let increment = update::inc(php_array!["y" => 1_i64]).unwrap();
    let update = Update::new(PhpArray::list([set_x3(), increment])).unwrap();
    let result = collection.update_many(&gt1(), &update, &none()).unwrap();
    assert_eq!(2, result.modified_count().unwrap());
    let documents = assert_two_x3(&collection);
    assert_equals(&Value::Int(1), &at(&documents[0], "y"));
}

#[test]
fn testUpdateManyWithPipeline() {
    if let Some(collection) = set_up("testUpdateManyWithPipeline") {
        let result = collection
            .update_many(&gt1(), &pipeline_x3(), &none())
            .unwrap();
        assert_eq!(2, result.modified_count().unwrap());
        assert_two_x3(&collection);
    }
}

/// Both values of `$pipelineAsArray`.
#[test]
fn testWatch() {
    let Some(collection) = set_up("testWatch") else {
        return;
    };
    let insert = php_array!["operationType" => query::eq("insert").unwrap()];
    let stages = PhpArray::list([stage::r#match(insert).unwrap()]);
    let pipeline = Pipeline::new(&stages).unwrap();
    for change_stream in [
        collection.watch(&stages, &none()),
        collection.watch(&pipeline, &none()),
    ] {
        let mut change_stream = change_stream.unwrap();
        collection.insert_one(&j("{'x': 3}"), &none()).unwrap();
        change_stream.next().unwrap();
        assert!(change_stream.valid());
        let event = change_stream.current().unwrap().unwrap();
        assert_equals(&Value::from("insert"), &at(&event, "operationType"));
    }
}
