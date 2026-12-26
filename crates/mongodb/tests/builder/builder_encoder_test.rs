//! Upstream: mongodb/mongodb tests/Builder/BuilderEncoderTest.php

use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_ext_mongodb::bson::UtcDateTime;
use php2rs_mongodb_mongodb::builder::{
    BuilderEncoder, FieldPath, Optional, Pipeline, Sort, accumulator, expression, query, stage,
    variable,
};
use php2rs_mongodb_mongodb::codec::Encoder;

use crate::builder::support::{canonical, date_time, object};

fn assert_same_pipeline(
    expected: PhpArray,
    pipeline: &Value,
    codec: &BuilderEncoder,
) -> Result<(), Thrown> {
    assert_eq!(
        canonical(codec.encode(pipeline)?)?,
        canonical(expected.into())?
    );
    Ok(())
}

fn assert_encodes(expected: PhpArray, stages: &PhpArray) -> Result<(), Thrown> {
    assert_same_pipeline(expected, &Pipeline::new(stages)?, &BuilderEncoder::new())
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/match/#equality-match>
#[test]
fn testPipeline() -> Result<(), Thrown> {
    assert_encodes(
        php_array![
            php_array!["$match" => php_array!["author" => "dave"]],
            php_array!["$limit" => 1],
        ],
        &php_array![
            stage::r#match(php_array!["author" => "dave"])?,
            stage::limit(1)?,
        ],
    )
}

#[test]
fn testMatchNumericFieldName() -> Result<(), Thrown> {
    let both = || -> Result<PhpArray, Thrown> {
        Ok(php_array![
            query::query(php_array![php_array!["2" => query::gt(3)?]])?,
            query::query(php_array![php_array!["2" => query::lt(4)?]])?,
        ])
    };
    let expected = || {
        php_array![
            php_array!["2" => php_array!["$gt" => 3]],
            php_array!["2" => php_array!["$lt" => 4]],
        ]
    };
    assert_encodes(
        php_array![
            php_array!["$match" => php_array!["1" => php_array!["$eq" => "dave"]]],
            php_array![
                "$match" => php_array!["1" => php_array!["$not" => php_array!["$eq" => "dave"]]],
            ],
            php_array!["$match" => php_array!["$and" => expected()]],
            php_array!["$match" => php_array!["$or" => expected()]],
            php_array!["$match" => php_array!["$nor" => expected()]],
        ],
        &php_array![
            stage::r#match(php_array![php_array!["1" => query::eq("dave")?]])?,
            stage::r#match(php_array![
                php_array!["1" => query::not(query::eq("dave")?)?]
            ])?,
            stage::r#match(php_array![query::and(both()?)?])?,
            stage::r#match(php_array![query::or(both()?)?])?,
            stage::r#match(php_array![query::nor(both()?)?])?,
        ],
    )
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/sort/#ascending-descending-sort>
#[test]
fn testSort() -> Result<(), Thrown> {
    assert_encodes(
        php_array![php_array!["$sort" => php_array!["age" => -1, "posts" => 1]]],
        &php_array![stage::sort(
            php_array!["age" => Sort::Desc, "posts" => Sort::Asc]
        )?],
    )
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/match/#perform-a-count>
#[test]
fn testPerformCount() -> Result<(), Thrown> {
    assert_encodes(
        php_array![
            php_array![
                "$match" => php_array![
                    "$or" => php_array![
                        php_array!["score" => php_array!["$gt" => 70, "$lt" => 90]],
                        php_array!["views" => php_array!["$gte" => 1000]],
                    ],
                ],
            ],
            php_array![
                "$group" => php_array!["_id" => Value::Null, "count" => php_array!["$sum" => 1]],
            ],
        ],
        &php_array![
            stage::r#match(php_array![query::or(php_array![
                query::query(php_array!["score" => php_array![query::gt(70)?, query::lt(90)?]])?,
                query::query(php_array!["views" => query::gte(1000)?])?,
            ])?])?,
            stage::group(Value::Null, php_array!["count" => accumulator::sum(1)?])?,
        ],
    )
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/filter/#examples>
#[test]
fn testExpressionFilter() -> Result<(), Thrown> {
    for limit in [Value::from(Optional::Undefined), Value::Int(1)] {
        let mut filter = php_array![
            "input" => "$items",
            "as" => "item",
            "cond" => php_array!["$gte" => php_array!["$$item.price", 100]],
        ];
        if matches!(limit, Value::Int(_)) {
            filter.insert("limit", limit.clone());
        }
        assert_encodes(
            php_array![php_array![
                "$project" => php_array!["items" => php_array!["$filter" => filter]],
            ]],
            &php_array![stage::project(php_array![
                "items" => expression::filter(
                    expression::array_field_path("items")?,
                    expression::gte(expression::variable("item.price")?, 100)?,
                    "item",
                    Optional::Undefined,
                    limit,
                )?,
            ])?],
        )?;
    }
    Ok(())
}

/// The stage of `testSlice` and of the custom encoders.
fn three_favorites() -> Result<Value, Thrown> {
    expression::slice(
        expression::array_field_path("items")?,
        3,
        Optional::Undefined,
    )
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/slice/#example>
#[test]
fn testSlice() -> Result<(), Thrown> {
    assert_encodes(
        php_array![php_array![
            "$project" => php_array![
                "name" => 1,
                "threeFavorites" => php_array!["$slice" => php_array!["$items", 3]],
            ],
        ]],
        &php_array![stage::project(
            php_array!["name" => 1, "threeFavorites" => three_favorites()?]
        )?],
    )
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/setWindowFields/#use-documents-window-to-obtain-cumulative-and-maximum-quantity-for-each-year>
#[test]
fn testSetWindowFields() -> Result<(), Thrown> {
    let undefined = Optional::Undefined;
    let quantity = || expression::int_field_path("quantity");
    assert_encodes(
        php_array![php_array![
            "$setWindowFields" => php_array![
                // The "date" key is optional for $year, but it is always
                // there for consistency.
                "partitionBy" => php_array!["$year" => php_array!["date" => "$orderDate"]],
                "sortBy" => php_array!["orderDate" => 1],
                "output" => php_array![
                    "cumulativeQuantityForYear" => php_array![
                        "$sum" => "$quantity",
                        "window" => php_array!["documents" => php_array!["unbounded", "current"]],
                    ],
                    "maximumQuantityForYear" => php_array![
                        "$max" => "$quantity",
                        "window" => php_array!["documents" => php_array!["unbounded", "unbounded"]],
                    ],
                ],
            ],
        ]],
        &php_array![stage::set_window_fields(
            object(php_array!["orderDate" => Sort::Asc]),
            object(php_array![
                "cumulativeQuantityForYear" => accumulator::output_window(
                    accumulator::sum(quantity()?)?,
                    php_array!["unbounded", "current"],
                    undefined,
                    undefined,
                )?,
                "maximumQuantityForYear" => accumulator::output_window(
                    accumulator::max(quantity()?)?,
                    php_array!["unbounded", "unbounded"],
                    undefined,
                    undefined,
                )?,
            ]),
            expression::year(expression::date_field_path("orderDate")?, undefined)?,
        )?],
    )
}

#[test]
fn testUnionWith() -> Result<(), Thrown> {
    assert_encodes(
        php_array![php_array![
            "$unionWith" => php_array![
                "coll" => "orders",
                "pipeline" => php_array![
                    php_array!["$match" => php_array!["status" => "A"]],
                    php_array!["$project" => php_array!["item" => 1, "status" => 1]],
                ],
            ],
        ]],
        &php_array![stage::union_with(
            "orders",
            Pipeline::new(&php_array![
                stage::r#match(php_array!["status" => "A"])?,
                stage::project(php_array!["item" => 1, "status" => 1])?,
            ])?,
        )?],
    )
}

/// <https://www.mongodb.com/docs/manual/reference/operator/aggregation/redact/>
#[test]
fn testRedactStage() -> Result<(), Thrown> {
    assert_encodes(
        php_array![
            php_array!["$match" => php_array!["status" => "A"]],
            php_array![
                "$redact" => php_array![
                    "$cond" => php_array![
                        "if" => php_array!["$eq" => php_array!["$level", 5]],
                        "then" => "$$PRUNE",
                        "else" => "$$DESCEND",
                    ],
                ],
            ],
        ],
        &php_array![
            stage::r#match(php_array!["status" => "A"])?,
            stage::redact(expression::cond(
                expression::eq(expression::field_path("level")?, 5)?,
                variable::prune(),
                variable::descend(),
            )?)?,
        ],
    )
}

#[test]
fn testDateTimeEncoding() -> Result<(), Thrown> {
    let immutable = date_time(1_735_000_000);
    let mutable = Value::new_object(DateTime::new(
        UtcDateTime::from_millis(1_735_000_000_000).date(),
    ));
    let utc = Value::new_object(UtcDateTime::new(&mutable)?);
    let format = |date: &Value| {
        expression::date_to_string(
            date.clone(),
            Optional::Undefined,
            Optional::Undefined,
            Optional::Undefined,
        )
    };
    let formatted = || php_array!["$dateToString" => php_array!["date" => utc.clone()]];
    assert_encodes(
        php_array![
            php_array![
                "$match" => php_array![
                    "utc" => utc.clone(),
                    "mutable" => utc.clone(),
                    "immutable" => utc.clone(),
                ],
            ],
            php_array![
                "$addFields" => php_array![
                    "utc" => formatted(),
                    "mutable" => formatted(),
                    "immutable" => formatted(),
                ],
            ],
        ],
        &php_array![
            stage::r#match(php_array![
                "utc" => utc.clone(),
                "mutable" => mutable.clone(),
                "immutable" => immutable.clone(),
            ])?,
            stage::add_fields(php_array![
                "utc" => format(&utc)?,
                "mutable" => format(&mutable)?,
                "immutable" => format(&immutable)?,
            ])?,
        ],
    )
}

/// The custom encoder of the tests: writes a prefix before a field path.
struct PrefixEncoder;

impl Encoder for PrefixEncoder {
    fn can_encode(&self, value: &Value) -> bool {
        value
            .as_object()
            .is_some_and(|object| object.downcast_ref::<FieldPath>().is_some())
    }

    fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        let path = value
            .as_object()
            .and_then(|object| object.downcast_ref::<FieldPath>())
            .expect("can_encode() accepts field paths only");
        Ok(format!("$prefix.{}", path.name()).into())
    }
}

fn assert_custom_encoder(codec: &BuilderEncoder) -> Result<(), Thrown> {
    assert_same_pipeline(
        php_array![php_array![
            "$project" => php_array![
                "threeFavorites" => php_array!["$slice" => php_array!["$prefix.items", 3]],
            ],
        ]],
        &Pipeline::new(&php_array![stage::project(
            php_array!["threeFavorites" => three_favorites()?]
        )?])?,
        codec,
    )
}

const FIELD_PATH_INTERFACE: &str = "MongoDB\\Builder\\Type\\FieldPathInterface";

#[test]
fn testCustomEncoder() -> Result<(), Thrown> {
    let encoder: Box<dyn Encoder> = Box::new(PrefixEncoder);
    assert_custom_encoder(&BuilderEncoder::with_encoders([(
        FIELD_PATH_INTERFACE.to_owned(),
        encoder,
    )]))
}

#[test]
fn testCustomEncoderIterable() -> Result<(), Thrown> {
    let encoders = (0..1).map(|_| {
        let encoder: Box<dyn Encoder> = Box::new(PrefixEncoder);
        (FIELD_PATH_INTERFACE.to_owned(), encoder)
    });
    assert_custom_encoder(&BuilderEncoder::with_encoders(encoders))
}
