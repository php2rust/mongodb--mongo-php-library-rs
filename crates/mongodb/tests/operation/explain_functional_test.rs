//! Upstream: mongodb/mongodb tests/Operation/ExplainFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_mongodb_mongodb::operation::{
    Aggregate, Count, Delete, DeleteMany, DeleteOne, Distinct, Explain, Explainable, Find,
    FindAndModify, FindOne, FindOneAndDelete, FindOneAndReplace, FindOneAndUpdate, Update,
    UpdateMany, UpdateOne,
};

use crate::support::*;

const INC: &str = "{'$inc': {'x': 1}}";

/// `provideVerbosityInformation()`: the verbosity, and whether the plan
/// has `executionStats` and `allPlansExecution`.
const VERBOSITIES: [(&str, bool, bool); 3] = [
    (Explain::VERBOSITY_ALL_PLANS, true, true),
    (Explain::VERBOSITY_EXEC_STATS, true, false),
    (Explain::VERBOSITY_QUERY, false, false),
];

type Operation = Box<dyn Explainable>;

/// Explains `operation` with each verbosity, with `documents` fixtures.
#[track_caller]
fn explain_verbosities(
    test: &str,
    documents: i64,
    operation: impl Fn(&str, &str) -> Result<Operation, Thrown>,
) {
    let Some(fixture) = functional(test) else {
        return;
    };
    if documents > 0 {
        fixture.create_fixtures(documents);
    }
    let operation = operation(&fixture.database, &fixture.collection).unwrap();
    for (verbosity, stats, all_plans) in VERBOSITIES {
        let result = explain(&fixture, &*operation, verbosity);
        assert_explain_result(&result, stats, all_plans);
    }
}

fn explain(fixture: &Functional, operation: &dyn Explainable, verbosity: &str) -> Value {
    let options = jav(
        "{'verbosity': '?0', 'typeMap': {'root': 'array', 'document': 'array'}}",
        &[Value::from(verbosity)],
    );
    Explain::new(&fixture.database, operation, &options)
        .unwrap()
        .execute(&fixture.manager)
        .unwrap()
}

/// `assertExplainResult()`.
#[track_caller]
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the arguments of the PHP method"
)]
fn assert_explain_result(result: &Value, stats: bool, all_plans: bool) {
    let result = match get(result, "shards") {
        Some(Value::Array(shards)) => shards.values().next().unwrap().clone(),
        _ => result.clone(),
    };
    let has = |path| get(&result, path).is_some();
    assert!(has("stages") || has("queryPlanner"), "{result:?}");
    assert_eq!(stats, has("executionStats"), "{result:?}");
    assert_eq!(
        all_plans,
        has("executionStats.allPlansExecution"),
        "{result:?}"
    );
}

#[test]
fn testCount() {
    explain_verbosities(
        "ExplainFunctionalTest::testCount",
        3,
        |database, collection| {
            Ok(Box::new(Count::new(
                database,
                collection,
                &j("{'x': {'$gte': 1}}"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testDelete() {
    explain_verbosities(
        "ExplainFunctionalTest::testDelete",
        3,
        |database, collection| {
            Ok(Box::new(Delete::new(
                database,
                collection,
                &j("{'_id': 1}"),
                1,
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testDeleteMany() {
    explain_verbosities(
        "ExplainFunctionalTest::testDeleteMany",
        3,
        |database, collection| {
            Ok(Box::new(DeleteMany::new(
                database,
                collection,
                &j("{'_id': {'$gt': 1}}"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testDeleteOne() {
    explain_verbosities(
        "ExplainFunctionalTest::testDeleteOne",
        3,
        |database, collection| {
            Ok(Box::new(DeleteOne::new(
                database,
                collection,
                &j("{'_id': 1}"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testDistinct() {
    explain_verbosities(
        "ExplainFunctionalTest::testDistinct",
        0,
        |database, collection| {
            Ok(Box::new(Distinct::new(
                database,
                collection,
                "x",
                &j("[]"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testFindAndModify() {
    explain_verbosities(
        "ExplainFunctionalTest::testFindAndModify",
        0,
        |database, collection| {
            Ok(Box::new(FindAndModify::new(
                database,
                collection,
                &ja("{'remove': true}"),
            )?))
        },
    );
}

#[test]
fn testFind() {
    explain_verbosities(
        "ExplainFunctionalTest::testFind",
        3,
        |database, collection| {
            Ok(Box::new(Find::new(
                database,
                collection,
                &j("[]"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testFindOne() {
    explain_verbosities(
        "ExplainFunctionalTest::testFindOne",
        1,
        |database, collection| {
            Ok(Box::new(FindOne::new(
                database,
                collection,
                &j("[]"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testFindOneAndDelete() {
    explain_verbosities(
        "ExplainFunctionalTest::testFindOneAndDelete",
        0,
        |database, collection| {
            Ok(Box::new(FindOneAndDelete::new(
                database,
                collection,
                &j("[]"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testFindOneAndReplace() {
    explain_verbosities(
        "ExplainFunctionalTest::testFindOneAndReplace",
        0,
        |database, collection| {
            Ok(Box::new(FindOneAndReplace::new(
                database,
                collection,
                &j("{'x': 1.1}"),
                &j("{'x': 5}"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testFindOneAndUpdate() {
    explain_verbosities(
        "ExplainFunctionalTest::testFindOneAndUpdate",
        0,
        |database, collection| {
            Ok(Box::new(FindOneAndUpdate::new(
                database,
                collection,
                &j("[]"),
                &j("{'$rename': {'x': 'y'}}"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testUpdate() {
    explain_verbosities(
        "ExplainFunctionalTest::testUpdate",
        3,
        |database, collection| {
            Ok(Box::new(Update::new(
                database,
                collection,
                &j("{'_id': {'$gt': 1}}"),
                &j(INC),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testUpdateMany() {
    explain_verbosities(
        "ExplainFunctionalTest::testUpdateMany",
        3,
        |database, collection| {
            Ok(Box::new(UpdateMany::new(
                database,
                collection,
                &j("{'_id': {'$gt': 1}}"),
                &j(INC),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testUpdateOne() {
    explain_verbosities(
        "ExplainFunctionalTest::testUpdateOne",
        3,
        |database, collection| {
            Ok(Box::new(UpdateOne::new(
                database,
                collection,
                &j("{'_id': {'$lte': 1}}"),
                &j(INC),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testAggregateOptimizedToQuery() {
    explain_verbosities(
        "ExplainFunctionalTest::testAggregateOptimizedToQuery",
        3,
        |database, collection| {
            Ok(Box::new(Aggregate::new(
                database,
                Some(collection),
                &ja("[{'$match': {'_id': {'$ne': 2}}}]"),
                &PhpArray::new(),
            )?))
        },
    );
}

#[test]
fn testAggregate() {
    let Some(fixture) = functional("ExplainFunctionalTest::testAggregate") else {
        return;
    };
    fixture.create_fixtures(3);
    // A $sort stage, so that the aggregate is not optimised to a query.
    let operation = Aggregate::new(
        &fixture.database,
        Some(&fixture.collection),
        &ja("[{'$group': {'_id': null}}, {'$sort': {'_id': 1}}]"),
        &PhpArray::new(),
    )
    .unwrap();
    let result = explain(&fixture, &operation, Explain::VERBOSITY_QUERY);
    assert_explain_result(&result, false, false);
}

#[test]
fn testFindMaxAwait() {
    let Some(fixture) = functional("ExplainFunctionalTest::testFindMaxAwait") else {
        return;
    };
    fixture.create_collection(&ja("{'capped': true, 'max': 100, 'size': 1048576}"));
    fixture.create_fixtures(2);
    let options = php_array![
        "cursorType" => Find::TAILABLE_AWAIT,
        "maxAwaitTimeMS" => 100_i64,
    ];
    let operation = Find::new(&fixture.database, &fixture.collection, &j("[]"), &options).unwrap();
    let commands = observe(|| {
        Explain::new(
            &fixture.database,
            &operation,
            &ja("{'typeMap': {'root': 'array', 'document': 'array'}}"),
        )
        .unwrap()
        .execute(&fixture.manager)
        .unwrap();
    });
    assert_eq!(1, commands.len());
    assert!(commands[0].at("explain.maxAwaitTimeMS").is_none());
    assert!(commands[0].at("explain.tailable").is_some());
    assert!(commands[0].at("explain.awaitData").is_some());
}

/// The `bypassDocumentValidation` of the explained update.
#[expect(
    clippy::option_option,
    reason = "no server, or a command without the option"
)]
fn bypass_document_validation(test: &str, bypass: bool) -> Option<Option<Value>> {
    let fixture = functional(test)?;
    fixture.create_fixtures(3);
    let operation = Update::new(
        &fixture.database,
        &fixture.collection,
        &j("{'_id': {'$gt': 1}}"),
        &j(INC),
        &php_array!["bypassDocumentValidation" => bypass],
    )
    .unwrap();
    let commands = observe(|| {
        Explain::new(&fixture.database, &operation, &PhpArray::new())
            .unwrap()
            .execute(&fixture.manager)
            .unwrap();
    });
    assert_eq!(1, commands.len());
    Some(commands[0].at("explain.bypassDocumentValidation"))
}

#[test]
fn testUpdateBypassDocumentValidationSetWhenTrue() {
    if let Some(value) = bypass_document_validation(
        "ExplainFunctionalTest::testUpdateBypassDocumentValidationSetWhenTrue",
        true,
    ) {
        assert_is_true(value);
    }
}

#[test]
fn testUpdateBypassDocumentValidationUnsetWhenFalse() {
    if let Some(value) = bypass_document_validation(
        "ExplainFunctionalTest::testUpdateBypassDocumentValidationUnsetWhenFalse",
        false,
    ) {
        assert!(value.is_none());
    }
}
