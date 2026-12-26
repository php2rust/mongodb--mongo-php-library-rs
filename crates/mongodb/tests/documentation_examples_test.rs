//! Upstream: mongodb/mongodb tests/DocumentationExamplesTest.php
//!
//! Each test has a collection of its own in place of `inventory`, `sales`,
//! `records` and `restaurants`, as the tests run in parallel.

use std::thread;
use std::time::{Duration, Instant};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_ext_mongodb::bson::UtcDateTime;
use php2rs_ext_mongodb::driver::{
    ReadConcern, ReadPreference, ServerApi, Session, WriteConcern, has_error_label,
};
use php2rs_mongodb_mongodb::functions::with_transaction;
use php2rs_mongodb_mongodb::operation::Watch;
use php2rs_mongodb_mongodb::{Client, Collection};

use crate::support::*;

fn set_up(test: &str) -> Option<(Functional, Collection)> {
    let fixture = functional(&format!("DocumentationExamplesTest::{test}"))?;
    let collection = fixture.collection();
    Some((fixture, collection))
}

/// A collection with `documents`, whose `_id` is new when they have none.
fn inventory(test: &str, documents: &str) -> Option<Collection> {
    let (fixture, collection) = set_up(test)?;
    let documents = ja(documents);
    let result = collection
        .insert_many(&documents, &PhpArray::new())
        .unwrap();
    let count = i64::try_from(documents.len()).unwrap();
    assert_eq!(count, result.inserted_count().unwrap());
    for id in result.inserted_ids().values() {
        if !matches!(id, Value::Int(_)) {
            assert_instance_of(OBJECT_ID, id);
        }
    }
    fixture.assert_collection_count(count);
    Some(collection)
}

/// `$db->inventory->find($filter)->toArray()`.
fn find(collection: &Collection, filter: &str, options: &str) -> Vec<Value> {
    let cursor = collection.find(&j(filter), &ja(options)).unwrap();
    cursor.to_array().unwrap()
}

/// `assertCursorCount()` for each filter.
#[track_caller]
fn assert_counts(collection: &Collection, filters: &[(&str, usize)]) {
    for (filter, count) in filters {
        assert_eq!(*count, find(collection, filter, "[]").len(), "{filter}");
    }
}

/// The documents have the fields `present`, and not the fields `absent`.
#[track_caller]
fn assert_fields(documents: &[Value], present: &[&str], absent: &[&str]) {
    assert_eq!(3, documents.len());
    for document in documents {
        for field in present {
            assert!(get(document, field).is_some(), "no {field}");
        }
        for field in absent {
            let value = get(document, field);
            assert!(value.is_none_or(|value| value.is_null()), "{field}");
        }
    }
}

#[test]
fn testExample_1_2() {
    let Some((fixture, collection)) = set_up("testExample_1_2") else {
        return;
    };
    let result = collection
        .insert_one(
            &j("{'item': 'canvas', 'qty': 100, 'tags': ['cotton'], 'size': {'h': 28, 'w': 35.5, 'uom': 'cm'}}"),
            &PhpArray::new(),
        )
        .unwrap();
    assert_eq!(1, result.inserted_count().unwrap());
    assert_instance_of(OBJECT_ID, result.inserted_id());
    fixture.assert_collection_count(1);
    assert_counts(&collection, &[("{'item': 'canvas'}", 1)]);
}

#[test]
fn testExample_3() {
    inventory(
        "testExample_3",
        "[{'item': 'journal', 'qty': 25, 'tags': ['blank', 'red'], 'size': {'h': 14, 'w': 21, 'uom': 'cm'}},
          {'item': 'mat', 'qty': 85, 'tags': ['gray'], 'size': {'h': 27.9, 'w': 35.5, 'uom': 'cm'}},
          {'item': 'mousepad', 'qty': 25, 'tags': ['gel', 'blue'], 'size': {'h': 19, 'w': 22.85, 'uom': 'cm'}}]",
    );
}

const SIZES: &str =
    "[{'item': 'journal', 'qty': 25, 'size': {'h': 14, 'w': 21, 'uom': 'cm'}, 'status': 'A'},
    {'item': 'notebook', 'qty': 50, 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}, 'status': 'A'},
    {'item': 'paper', 'qty': 100, 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}, 'status': 'D'},
    {'item': 'planner', 'qty': 75, 'size': {'h': 22.85, 'w': 30, 'uom': 'cm'}, 'status': 'D'},
    {'item': 'postcard', 'qty': 45, 'size': {'h': 10, 'w': 15.25, 'uom': 'cm'}, 'status': 'A'}]";

#[test]
fn testExample_6_13() {
    if let Some(collection) = inventory("testExample_6_13", SIZES) {
        assert_counts(
            &collection,
            &[
                ("[]", 5),
                ("{'status': 'D'}", 2),
                ("{'status': {'$in': ['A', 'D']}}", 5),
                ("{'status': 'A', 'qty': {'$lt': 30}}", 1),
                ("{'$or': [{'status': 'A'}, {'qty': {'$lt': 30}}]}", 3),
                (
                    "{'status': 'A', '$or': [{'qty': {'$lt': 30}}, {'item': {'$regex': '^p'}}]}",
                    2,
                ),
            ],
        );
    }
}

#[test]
fn testExample_14_19() {
    if let Some(collection) = inventory("testExample_14_19", SIZES) {
        assert_counts(
            &collection,
            &[
                ("{'size': {'h': 14, 'w': 21, 'uom': 'cm'}}", 1),
                ("{'size': {'w': 21, 'h': 14, 'uom': 'cm'}}", 0),
                ("{'size.uom': 'in'}", 2),
                ("{'size.h': {'$lt': 15}}", 4),
                (
                    "{'size.h': {'$lt': 15}, 'size.uom': 'in', 'status': 'D'}",
                    1,
                ),
            ],
        );
    }
}

#[test]
fn testExample_20_28() {
    let documents = "[{'item': 'journal', 'qty': 25, 'tags': ['blank', 'red'], 'dim_cm': [14, 21]},
        {'item': 'notebook', 'qty': 50, 'tags': ['red', 'blank'], 'dim_cm': [14, 21]},
        {'item': 'paper', 'qty': 100, 'tags': ['red', 'blank', 'plain'], 'dim_cm': [14, 21]},
        {'item': 'planner', 'qty': 75, 'tags': ['blank', 'red'], 'dim_cm': [22.85, 30]},
        {'item': 'postcard', 'qty': 45, 'tags': ['blue'], 'dim_cm': [10, 15.25]}]";
    if let Some(collection) = inventory("testExample_20_28", documents) {
        assert_counts(
            &collection,
            &[
                ("{'tags': ['red', 'blank']}", 1),
                ("{'tags': {'$all': ['red', 'blank']}}", 4),
                ("{'tags': 'red'}", 4),
                ("{'dim_cm': {'$gt': 25}}", 1),
                ("{'dim_cm': {'$gt': 15, '$lt': 20}}", 4),
                ("{'dim_cm': {'$elemMatch': {'$gt': 22, '$lt': 30}}}", 1),
                ("{'dim_cm.1': {'$gt': 25}}", 1),
                ("{'tags': {'$size': 3}}", 1),
            ],
        );
    }
}

#[test]
fn testExample_29_37() {
    let documents = "[{'item': 'journal', 'instock': [{'warehouse': 'A', 'qty': 5}, {'warehouse': 'C', 'qty': 15}]},
        {'item': 'notebook', 'instock': [{'warehouse': 'C', 'qty': 5}]},
        {'item': 'paper', 'instock': [{'warehouse': 'A', 'qty': 60}, {'warehouse': 'B', 'qty': 15}]},
        {'item': 'planner', 'instock': [{'warehouse': 'A', 'qty': 40}, {'warehouse': 'B', 'qty': 5}]},
        {'item': 'postcard', 'instock': [{'warehouse': 'B', 'qty': 15}, {'warehouse': 'C', 'qty': 35}]}]";
    if let Some(collection) = inventory("testExample_29_37", documents) {
        assert_counts(
            &collection,
            &[
                ("{'instock': {'warehouse': 'A', 'qty': 5}}", 1),
                ("{'instock': {'qty': 5, 'warehouse': 'A'}}", 0),
                ("{'instock.0.qty': {'$lte': 20}}", 3),
                ("{'instock.qty': {'$lte': 20}}", 5),
                (
                    "{'instock': {'$elemMatch': {'qty': 5, 'warehouse': 'A'}}}",
                    1,
                ),
                (
                    "{'instock': {'$elemMatch': {'qty': {'$gt': 10, '$lte': 20}}}}",
                    3,
                ),
                ("{'instock.qty': {'$gt': 10, '$lte': 20}}", 4),
                ("{'instock.qty': 5, 'instock.warehouse': 'A'}", 2),
            ],
        );
    }
}

#[test]
fn testExample_38_41() {
    let documents = "[{'_id': 1, 'item': null}, {'_id': 2}]";
    if let Some(collection) = inventory("testExample_38_41", documents) {
        assert_counts(
            &collection,
            &[
                ("{'item': null}", 2),
                ("{'item': {'$type': 10}}", 1),
                ("{'item': {'$exists': false}}", 1),
            ],
        );
    }
}

#[test]
fn testExample_42_50() {
    let documents = "[{'item': 'journal', 'status': 'A', 'size': {'h': 14, 'w': 21, 'uom': 'cm'}, 'instock': [{'warehouse': 'A', 'qty': 5}]},
        {'item': 'notebook', 'status': 'A', 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}, 'instock': [{'warehouse': 'C', 'qty': 5}]},
        {'item': 'paper', 'status': 'D', 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}, 'instock': [{'warehouse': 'A', 'qty': 60}]},
        {'item': 'planner', 'status': 'D', 'size': {'h': 22.85, 'w': 30, 'uom': 'cm'}, 'instock': [{'warehouse': 'A', 'qty': 40}]},
        {'item': 'postcard', 'status': 'A', 'size': {'h': 10, 'w': 15.25, 'uom': 'cm'}, 'instock': [{'warehouse': 'B', 'qty': 15}, {'warehouse': 'C', 'qty': 35}]}]";
    let Some(collection) = inventory("testExample_42_50", documents) else {
        return;
    };
    let available = |options: &str| find(&collection, "{'status': 'A'}", options);
    assert_fields(
        &available("[]"),
        &["_id", "item", "status", "size", "instock"],
        &[],
    );
    assert_fields(
        &available("{'projection': {'item': 1, 'status': 1}}"),
        &["_id", "item", "status"],
        &["size", "instock"],
    );
    assert_fields(
        &available("{'projection': {'item': 1, 'status': 1, '_id': 0}}"),
        &["item", "status"],
        &["_id", "size", "instock"],
    );
    assert_fields(
        &available("{'projection': {'status': 0, 'instock': 0}}"),
        &["_id", "item", "size"],
        &["status", "instock"],
    );
    assert_fields(
        &available("{'projection': {'item': 1, 'status': 1, 'size.uom': 1}}"),
        &["_id", "item", "status", "size", "size.uom"],
        &["instock", "size.h", "size.w"],
    );
    assert_fields(
        &available("{'projection': {'size.uom': 0}}"),
        &[
            "_id", "item", "status", "size", "instock", "size.h", "size.w",
        ],
        &["size.uom"],
    );
    let documents = available("{'projection': {'item': 1, 'status': 1, 'instock.qty': 1}}");
    assert_fields(
        &documents,
        &["_id", "item", "status", "instock", "instock.0.qty"],
        &["size", "instock.0.warehouse"],
    );
    let documents =
        available("{'projection': {'item': 1, 'status': 1, 'instock': {'$slice': -1}}}");
    assert_fields(
        &documents,
        &["_id", "item", "status", "instock", "instock.0"],
        &["size", "instock.1"],
    );
}

#[test]
fn testAggregationProjectionExample_1() {
    let documents = "[{'item': 'journal', 'status': 'A', 'size': {'h': 14, 'w': 21, 'uom': 'cm'}},
        {'item': 'notebook', 'status': 'A', 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}},
        {'item': 'paper', 'status': 'D', 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}}]";
    let Some(collection) = inventory("testAggregationProjectionExample_1", documents) else {
        return;
    };
    let documents = find(
        &collection,
        "[]",
        "{'projection': {
            '_id': 0,
            'item': 1,
            'status': {'$switch': {
                'branches': [
                    {'case': {'$eq': ['$status', 'A']}, 'then': 'Available'},
                    {'case': {'$eq': ['$status', 'D']}, 'then': 'Discontinued'}
                ],
                'default': 'No status found'
            }},
            'area': {'$concat': [{'$toString': {'$multiply': ['$size.h', '$size.w']}}, ' ', '$size.uom']},
            'reportNumber': {'$literal': 1}
        }}",
    );
    assert_fields(
        &documents,
        &["item", "status", "area", "reportNumber"],
        &["_id"],
    );
    for document in &documents {
        assert!(matches!(at(document, "status"), Value::String(_)));
        assert!(matches!(at(document, "area"), Value::String(_)));
        assert!(same(&Value::Int(1), &at(document, "reportNumber")));
    }
}

#[test]
fn testExample_51_54() {
    let documents = "[{'item': 'canvas', 'qty': 100, 'size': {'h': 28, 'w': 35.5, 'uom': 'cm'}, 'status': 'A'},
        {'item': 'journal', 'qty': 25, 'size': {'h': 14, 'w': 21, 'uom': 'cm'}, 'status': 'A'},
        {'item': 'mat', 'qty': 85, 'size': {'h': 27.9, 'w': 35.5, 'uom': 'cm'}, 'status': 'A'},
        {'item': 'mousepad', 'qty': 25, 'size': {'h': 19, 'w': 22.85, 'uom': 'cm'}, 'status': 'P'},
        {'item': 'notebook', 'qty': 50, 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}, 'status': 'P'},
        {'item': 'paper', 'qty': 100, 'size': {'h': 8.5, 'w': 11, 'uom': 'in'}, 'status': 'D'},
        {'item': 'planner', 'qty': 75, 'size': {'h': 22.85, 'w': 30, 'uom': 'cm'}, 'status': 'D'},
        {'item': 'postcard', 'qty': 45, 'size': {'h': 10, 'w': 15.25, 'uom': 'cm'}, 'status': 'A'},
        {'item': 'sketchbook', 'qty': 80, 'size': {'h': 14, 'w': 21, 'uom': 'cm'}, 'status': 'A'},
        {'item': 'sketch pad', 'qty': 95, 'size': {'h': 22.85, 'w': 30.5, 'uom': 'cm'}, 'status': 'A'}]";
    let Some(collection) = inventory("testExample_51_54", documents) else {
        return;
    };
    let update =
        j("{'$set': {'size.uom': 'cm', 'status': 'P'}, '$currentDate': {'lastModified': true}}");
    let options = PhpArray::new();
    let result = collection
        .update_one(&j("{'item': 'paper'}"), &update, &options)
        .unwrap();
    assert_eq!(1, result.matched_count().unwrap());
    assert_eq!(1, result.modified_count().unwrap());
    assert_counts(
        &collection,
        &[(
            "{'item': 'paper', 'size.uom': 'cm', 'status': 'P', 'lastModified': {'$type': 9}}",
            1,
        )],
    );
    let result = collection
        .update_many(&j("{'qty': {'$lt': 50}}"), &update, &options)
        .unwrap();
    assert_eq!(3, result.matched_count().unwrap());
    assert_eq!(3, result.modified_count().unwrap());
    assert_counts(
        &collection,
        &[(
            "{'qty': {'$lt': 50}, 'size.uom': 'cm', 'status': 'P', 'lastModified': {'$type': 9}}",
            3,
        )],
    );
    let paper = "{'item': 'paper', 'instock': [{'warehouse': 'A', 'qty': 60}, {'warehouse': 'B', 'qty': 40}]}";
    let result = collection
        .replace_one(&j("{'item': 'paper'}"), &j(paper), &options)
        .unwrap();
    assert_eq!(1, result.matched_count().unwrap());
    assert_eq!(1, result.modified_count().unwrap());
    assert_counts(&collection, &[(paper, 1)]);
}

#[test]
fn testExample_55_58() {
    let documents = SIZES.replace("'uom': 'in'}, 'status': 'A'", "'uom': 'in'}, 'status': 'P'");
    let Some(collection) = inventory("testExample_55_58", &documents) else {
        return;
    };
    let options = PhpArray::new();
    let result = collection
        .delete_many(&j("{'status': 'A'}"), &options)
        .unwrap();
    assert_eq!(2, result.deleted_count().unwrap());
    assert_counts(&collection, &[("{'status': 'A'}", 0)]);
    let result = collection
        .delete_one(&j("{'status': 'D'}"), &options)
        .unwrap();
    assert_eq!(1, result.deleted_count().unwrap());
    assert_counts(&collection, &[("{'status': 'D'}", 1)]);
    let result = collection.delete_many(&j("[]"), &options).unwrap();
    assert_eq!(2, result.deleted_count().unwrap());
    assert_counts(&collection, &[("[]", 0)]);
}

#[test]
fn testChangeStreamExample_1_4() {
    let Some((fixture, collection)) = set_up("testChangeStreamExample_1_4") else {
        return;
    };
    fixture.create_collection(&PhpArray::new());
    let watch = |pipeline: &str, options: PhpArray| {
        let mut change_stream = collection.watch(&ja(pipeline), &options).unwrap();
        change_stream.rewind().unwrap();
        change_stream
    };
    let has_no_change = |pipeline: &str, options: PhpArray| {
        let mut change_stream = watch(pipeline, options);
        assert!(change_stream.current().unwrap().is_none());
        change_stream.next().unwrap();
        assert!(change_stream.current().unwrap().is_none());
        change_stream
    };
    let assert_insert = |id: i64, x: &str, change: &Value| {
        let expected = jv(
            "{'operationType': 'insert', 'fullDocument': {'_id': '?0', 'x': '?1'}, 'ns': {'db': '?2', 'coll': '?3'}, 'documentKey': {'_id': '?0'}}",
            &[
                Value::Int(id),
                Value::from(x),
                Value::from(fixture.database.as_str()),
                Value::from(fixture.collection.as_str()),
            ],
        );
        assert_matches_document(&expected, change);
    };

    has_no_change("[]", PhpArray::new());
    let lookup = php_array!["fullDocument" => Watch::FULL_DOCUMENT_UPDATE_LOOKUP];
    let mut change_stream = has_no_change("[]", lookup);
    let documents = ja("[{'_id': 1, 'x': 'foo'}, {'_id': 2, 'x': 'bar'}]");
    let result = collection
        .insert_many(&documents, &PhpArray::new())
        .unwrap();
    assert_eq!(2, result.inserted_count().unwrap());
    change_stream.next().unwrap();
    assert!(change_stream.valid());
    assert_insert(1, "foo", &change_stream.current().unwrap().unwrap());

    let token = change_stream.resume_token().unwrap().clone();
    let resumed = watch("[]", php_array!["resumeAfter" => token]);
    assert_insert(2, "bar", &resumed.current().unwrap().unwrap());

    has_no_change(
        "[{'$match': {'fullDocument.username': 'alice'}}, {'$addFields': {'newField': 'this is an added field!'}}]",
        PhpArray::new(),
    );
}

/// The server accepts the pipeline.
fn aggregates(test: &str, pipeline: &str) {
    if let Some((_, collection)) = set_up(test) {
        let cursor = collection
            .aggregate(&ja(pipeline), &PhpArray::new())
            .unwrap();
        assert_eq!(
            cursor.to_array().unwrap(),
            [] as [php2rs_compatibility_tools::value::Value; 0]
        );
    }
}

#[test]
fn testAggregation_example_1() {
    aggregates(
        "testAggregation_example_1",
        "[{'$match': {'items.fruit': 'banana'}}, {'$sort': {'date': 1}}]",
    );
}

#[test]
fn testAggregation_example_2() {
    aggregates(
        "testAggregation_example_2",
        "[{'$unwind': '$items'},
          {'$match': {'items.fruit': 'banana'}},
          {'$group': {'_id': {'day': {'$dayOfWeek': '$date'}}, 'count': {'$sum': '$items.quantity'}}},
          {'$project': {'dayOfWeek': '$_id.day', 'numberSold': '$count', '_id': 0}},
          {'$sort': {'numberSold': 1}}]",
    );
}

#[test]
fn testAggregation_example_3() {
    aggregates(
        "testAggregation_example_3",
        "[{'$unwind': '$items'},
          {'$group': {
              '_id': {'day': {'$dayOfWeek': '$date'}},
              'items_sold': {'$sum': '$items.quantity'},
              'revenue': {'$sum': {'$multiply': ['$items.quantity', '$items.price']}}
          }},
          {'$project': {
              'day': '$_id.day',
              'revenue': 1,
              'items_sold': 1,
              'discount': {'$cond': {'if': {'$lte': ['$revenue', 250]}, 'then': 25, 'else': 0}}
          }}]",
    );
}

#[test]
fn testAggregation_example_4() {
    aggregates(
        "testAggregation_example_4",
        "[{'$lookup': {
              'from': 'air_airlines',
              'let': {'constituents': '$airlines'},
              'pipeline': [{'$match': {'$expr': {'$in': ['$name', '$constituents']}}}],
              'as': 'airlines'
          }},
          {'$project': {
              '_id': 0,
              'name': 1,
              'airlines': {'$filter': {
                  'input': '$airlines',
                  'as': 'airline',
                  'cond': {'$eq': ['$$airline.country', 'Canada']}
              }}
          }}]",
    );
}

#[test]
fn testRunCommand_example_1() {
    if let Some((fixture, _)) = set_up("testRunCommand_example_1") {
        let cursor = fixture
            .database()
            .command(&j("{'buildInfo': 1}"), &PhpArray::new())
            .unwrap();
        assert_eq!(1, cursor.to_array().unwrap().len());
    }
}

#[test]
fn testIndex_example_1() {
    if let Some((_, collection)) = set_up("testIndex_example_1") {
        let name = collection.create_index(&j("{'score': 1}"), &PhpArray::new());
        assert_eq!("score_1", name.unwrap());
    }
}

#[test]
fn testIndex_example_2() {
    if let Some((_, collection)) = set_up("testIndex_example_2") {
        let name = collection.create_index(
            &j("{'cuisine': 1, 'name': 1}"),
            &ja("{'partialFilterExpression': {'rating': {'$gt': 5}}}"),
        );
        assert_eq!("cuisine_1_name_1", name.unwrap());
    }
}

fn client() -> Client {
    Client::new(uri().as_deref(), &PhpArray::new(), &PhpArray::new()).unwrap()
}

fn majority(timeout: Option<i64>) -> Value {
    let majority = Value::from(WriteConcern::MAJORITY);
    WriteConcern::new(&majority, timeout, None)
        .unwrap()
        .object()
}

fn collection_of(client: &Client, database: &str, name: &str, options: &PhpArray) -> Collection {
    client.select_collection(database, name, options).unwrap()
}

/// The client, and the session as an option, of the transaction examples.
struct Example {
    client: Client,
    session: Value,
    database: String,
}

impl Example {
    fn new(test: &str) -> Option<Self> {
        let database = own_database(test);
        let fixture = functional_in(&database, &format!("DocumentationExamplesTest::{test}"))?;
        for name in ["employees", "events"] {
            fixture
                .database()
                .create_collection(name, &PhpArray::new())
                .ok();
        }
        let client = client();
        let session = Value::new_object(client.start_session(&PhpArray::new()).unwrap());
        Some(Self {
            client,
            session,
            database,
        })
    }

    fn session(&self) -> &Session {
        self.session.as_object().unwrap().downcast_ref().unwrap()
    }

    fn options(&self) -> PhpArray {
        php_array!["session" => self.session.clone()]
    }

    /// `updateEmployeeInfo1()` and `updateEmployeeInfo3()`.
    fn update_employee_info(&self) -> Result<(), Thrown> {
        self.session().start_transaction(&php_array![
            "readConcern" => ReadConcern::new(Some("snapshot")).object(),
            "writeConcern" => majority(None),
        ])?;
        let write = || {
            let collection =
                |name| collection_of(&self.client, &self.database, name, &PhpArray::new());
            collection("employees").update_one(
                &j("{'employee': 3}"),
                &j("{'$set': {'status': 'Inactive'}}"),
                &self.options(),
            )?;
            collection("events").insert_one(
                &j("{'employee': 3, 'status': {'new': 'Inactive', 'old': 'Active'}}"),
                &self.options(),
            )
        };
        if let Err(error) = write() {
            self.session().abort_transaction()?;
            return Err(error);
        }
        // `commitWithRetry3()`.
        loop {
            match self.session().commit_transaction() {
                Err(error) if has_error_label(&error, "UnknownTransactionCommitResult") => {}
                result => return result,
            }
        }
    }

    fn event_count(&self) -> i64 {
        collection_of(&self.client, &self.database, "events", &PhpArray::new())
            .count_documents(&j("[]"), &PhpArray::new())
            .unwrap()
    }

    fn drop_database(&self) {
        self.client
            .drop_database(&self.database, &PhpArray::new())
            .unwrap();
    }
}

#[test]
fn testTransactions_intro_example_1() {
    if let Some(example) = Example::new("intro_example_1") {
        example.update_employee_info().unwrap();
        assert_eq!(1, example.event_count());
        example.drop_database();
    }
}

#[test]
fn testTransactions_retry_example_3() {
    let Some(example) = Example::new("retry_example_3") else {
        return;
    };
    // `runTransactionWithRetry3()`.
    loop {
        match example.update_employee_info() {
            Err(error) if has_error_label(&error, "TransientTransactionError") => {}
            result => break result.unwrap(),
        }
    }
    assert_eq!(1, example.event_count());
    example.drop_database();
}

/// A read concern of the majority, a write concern of the majority with a
/// timeout, and a secondary if `secondary`.
fn causal_options(secondary: bool) -> PhpArray {
    let mut options = php_array![
        "readConcern" => ReadConcern::new(Some(ReadConcern::MAJORITY)).object(),
        "writeConcern" => majority(Some(1000)),
    ];
    if secondary {
        let preference = ReadPreference::new(ReadPreference::SECONDARY).unwrap();
        options.insert("readPreference", preference.object());
    }
    options
}

/// Upstream reads from a secondary, and skips the test if there is none.
/// This test reads from the primary then.
#[test]
fn testCausalConsistency() {
    let Some((fixture, items)) = set_up("testCausalConsistency") else {
        return;
    };
    let now = || UtcDateTime::now().object();
    let item = jv("{'sku': '111', 'name': 'Peanuts', 'start': '?0'}", &[now()]);
    items.insert_one(&item, &PhpArray::new()).unwrap();
    let hello = fixture.command("admin", &j("{'hello': 1}"));
    let has_secondary = get(&hello, "hosts.1").is_some();

    let client = client();
    let items = |options: &PhpArray| {
        collection_of(&client, &fixture.database, &fixture.collection, options)
    };
    let causal = || {
        let options = php_array!["causalConsistency" => true];
        Value::new_object(client.start_session(&options).unwrap())
    };
    let first_object = causal();
    let first: &Session = first_object.as_object().unwrap().downcast_ref().unwrap();
    let in_first = php_array!["session" => first_object.clone()];
    let date = now();
    let writer = items(&causal_options(false));
    writer
        .update_one(
            &j("{'sku': '111', 'end': {'$exists': false}}"),
            &jv("{'$set': {'end': '?0'}}", std::slice::from_ref(&date)),
            &in_first,
        )
        .unwrap();
    let nuts = jv(
        "{'sku': '111-nuts', 'name': 'Pecans', 'start': '?0'}",
        &[date],
    );
    writer.insert_one(&nuts, &in_first).unwrap();

    let second_object = causal();
    let second: &Session = second_object.as_object().unwrap().downcast_ref().unwrap();
    second
        .advance_cluster_time(&first.cluster_time().unwrap())
        .unwrap();
    second
        .advance_operation_time(&first.operation_time().unwrap())
        .unwrap();
    let found = items(&causal_options(has_secondary))
        .find(
            &j("{'end': {'$exists': false}}"),
            &php_array!["session" => second_object.clone()],
        )
        .unwrap()
        .to_array()
        .unwrap();
    assert_eq!(1, found.len());
    assert_equals(&Value::from("111-nuts"), &at(&found[0], "sku"));
}

/// `waitForSnapshot()`: a snapshot has the collection's documents.
fn wait_for_snapshot(client: &Client, collection: &Collection) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let found = collection.find_one(&j("[]"), &snapshot(client));
        match found {
            Ok(document) if !document.is_null() => return,
            // SnapshotUnavailable
            Err(error) if error.code != 246 => panic!("{error:?}"),
            _ => thread::sleep(Duration::from_millis(1)),
        }
    }
}

/// `$client->startSession(['snapshot' => true])` as an option.
fn snapshot(client: &Client) -> PhpArray {
    let session = client
        .start_session(&php_array!["snapshot" => true])
        .unwrap();
    php_array!["session" => Value::new_object(session)]
}

#[test]
fn testSnapshotQueries() {
    let database = own_database("SnapshotQueries");
    let test = "DocumentationExamplesTest::testSnapshotQueries";
    let Some(fixture) = functional_in(&database, test) else {
        return;
    };
    let client = client();
    let filled = |name: &str, documents: &PhpArray| {
        let collection = collection_of(&client, &database, name, &PhpArray::new());
        collection.drop(&PhpArray::new()).unwrap();
        collection.insert_many(documents, &PhpArray::new()).unwrap();
        wait_for_snapshot(&client, &collection);
        collection
    };
    let cats = filled(
        "cats",
        &ja("[{'name': 'Whiskers', 'color': 'white', 'adoptable': true},
              {'name': 'Garfield', 'color': 'orange', 'adoptable': false}]"),
    );
    let dogs = filled(
        "dogs",
        &ja("[{'name': 'Toto', 'color': 'black', 'adoptable': true},
              {'name': 'Milo', 'color': 'black', 'adoptable': false},
              {'name': 'Brian', 'color': 'white', 'adoptable': true}]"),
    );
    let count = |collection: &Collection, pipeline: &str, options: &PhpArray| {
        let cursor = collection.aggregate(&ja(pipeline), options).unwrap();
        match at(&cursor.to_array().unwrap()[0], "count") {
            Value::Int(count) => count,
            other => panic!("{other:?}"),
        }
    };
    let options = snapshot(&client);
    let adoptable = "[{'$match': {'adoptable': true}}, {'$count': 'count'}]";
    let pets = count(&cats, adoptable, &options) + count(&dogs, adoptable, &options);
    assert_eq!(3, pets);

    let sales = filled(
        "sales",
        &jav(
            "[{'shoeType': 'boot', 'price': 30, 'saleDate': '?0'}]",
            &[UtcDateTime::now().object()],
        ),
    );
    let daily_sales = "[{'$match': {'$expr': {'$gt': ['$saleDate', {'$dateSubtract': {'startDate': '$$NOW', 'unit': 'day', 'amount': 1}}]}}}, {'$count': 'count'}]";
    assert_eq!(1, count(&sales, daily_sales, &snapshot(&client)));
    fixture.drop_database();
}

#[test]
fn testVersionedApi() {
    let Some(uri) = uri() else {
        return skipped("DocumentationExamplesTest::testVersionedApi");
    };
    for (strict, deprecation_errors) in [
        (None, None),
        (Some(true), None),
        (Some(false), None),
        (Some(false), Some(true)),
    ] {
        let api = ServerApi::new(ServerApi::V1, strict, deprecation_errors).unwrap();
        let options = php_array!["serverApi" => api.object()];
        let client = Client::new(Some(&uri), &PhpArray::new(), &options).unwrap();
        let database = client
            .select_database(&database_name(), &PhpArray::new())
            .unwrap();
        let commands = observe(|| {
            database
                .command(&j("{'ping': 1}"), &PhpArray::new())
                .unwrap();
        });
        let command = &commands[0];
        assert_equals(&Value::from("1"), &command.at("apiVersion").unwrap());
        assert_eq!(strict.map(Value::Bool), command.at("apiStrict"));
        assert_eq!(
            deprecation_errors.map(Value::Bool),
            command.at("apiDeprecationErrors")
        );
    }
}

/// Upstream needs a server from 5.0.0 to 5.0.8, which refuses `count`.
/// This test uses a command that all servers refuse.
#[test]
fn testVersionedApiMigration() {
    let test = "testVersionedApiMigration";
    let Some((fixture, collection)) = set_up(test) else {
        return;
    };
    let api = ServerApi::new(ServerApi::V1, Some(true), None).unwrap();
    let options = php_array!["serverApi" => api.object()];
    let client = Client::new(uri().as_deref(), &PhpArray::new(), &options).unwrap();
    let sales = collection_of(
        &client,
        &fixture.database,
        collection.collection_name(),
        &PhpArray::new(),
    );
    let documents = PhpArray::list((1..=8_i64).map(|id| Value::Array(php_array!["_id" => id])));
    sales.insert_many(&documents, &PhpArray::new()).unwrap();
    let thrown = client
        .select_database(&fixture.database, &PhpArray::new())
        .unwrap()
        .command(
            &Value::Array(php_array!["collStats" => fixture.collection.as_str()]),
            &PhpArray::new(),
        )
        .unwrap_err();
    // APIStrictError
    assert_eq!(323, thrown.code);
    let message = thrown.message.to_string_lossy();
    assert!(
        message.starts_with(
            "Provided apiStrict:true, but the command collStats is not in API Version 1"
        )
    );
    let count = sales.count_documents(&j("[]"), &PhpArray::new());
    assert_eq!(8, count.unwrap());
}

#[test]
fn testWithTransactionExample() {
    let Some((fixture, foo)) = set_up("testWithTransactionExample") else {
        return;
    };
    let other = own_database("WithTransactionExample");
    let client = client();
    let options = php_array!["writeConcern" => majority(Some(1000))];
    let bar = collection_of(&client, &other, "bar", &options);
    bar.drop(&PhpArray::new()).unwrap();
    let foo = collection_of(&client, &fixture.database, foo.collection_name(), &options);
    foo.insert_one(&j("{'abc': 0}"), &PhpArray::new()).unwrap();
    bar.insert_one(&j("{'xyz': 0}"), &PhpArray::new()).unwrap();

    let session = client.start_session(&PhpArray::new()).unwrap();
    let object = Value::new_object(session);
    let session: &Session = object.as_object().unwrap().downcast_ref().unwrap();
    let in_session = php_array!["session" => object.clone()];
    let callback = |_: &Session| {
        foo.insert_one(&j("{'abc': 1}"), &in_session)?;
        bar.insert_one(&j("{'xyz': 999}"), &in_session)?;
        Ok(())
    };
    with_transaction(session, callback, &PhpArray::new()).unwrap();
    for collection in [&foo, &bar] {
        let count = collection.count_documents(&j("[]"), &PhpArray::new());
        assert_eq!(2, count.unwrap());
    }
    client.drop_database(&other, &PhpArray::new()).unwrap();
}
