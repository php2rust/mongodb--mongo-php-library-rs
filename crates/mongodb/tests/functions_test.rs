//! Upstream: mongodb/mongodb tests/FunctionsTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use php2rs_ext_mongodb::driver::WriteConcern;
use php2rs_mongodb_mongodb::builder::stage;
use php2rs_mongodb_mongodb::functions::{
    apply_type_map_to_document, create_field_path_type_map, document_to_array, is_builder_pipeline,
    is_first_key_operator, is_last_pipeline_operator_write, is_pipeline,
    is_write_concern_acknowledged,
};

use crate::support::*;

const BSON_DOCUMENT: &str = "MongoDB\\Model\\BSONDocument";
const BSON_ARRAY: &str = "MongoDB\\Model\\BSONArray";

/// `provideDocumentCasts()`.
const CASTS: [fn(PhpArray) -> Value; 4] = [Value::Array, object, bson_document, document];

/// `provideInvalidDocumentValuesForChecks()`.
fn scalars() -> [Value; 4] {
    [
        Value::Int(123),
        Value::Float(3.14),
        Value::from("foo"),
        Value::Bool(true),
    ]
}

/// `provideDocumentAndTypeMap()`.
#[test]
fn testApplyTypeMapToDocument() {
    let bar = || php_array!["foo" => "bar"];
    let list = || PhpArray::list([1_i64, 2, 3].map(Value::Int));
    let document = php_array!["x" => 1_i64, "y" => object(bar()), "z" => list()];
    assert_equals(
        &object(document.clone()),
        &apply_type_map_to_document(
            &Value::Array(document.clone()),
            &ja("{'root': 'object', 'document': 'stdClass', 'array': 'array'}"),
        )
        .unwrap(),
    );
    assert_equals(
        &bson_document(php_array![
            "x" => 1_i64,
            "y" => bson_document(bar()),
            "z" => bson_array(list()),
        ]),
        &apply_type_map_to_document(
            &Value::Array(document),
            &php_array![
                "root" => BSON_DOCUMENT,
                "document" => BSON_DOCUMENT,
                "array" => BSON_ARRAY,
            ],
        )
        .unwrap(),
    );
    assert_equals(
        &jv(
            "{'x': 1, 'random': '?0', 'value': {'bar': 'baz', 'embedded': '?0'}}",
            &[object(bar())],
        ),
        &apply_type_map_to_document(
            &j(
                "{'x': 1, 'random': {'foo': 'bar'}, 'value': {'bar': 'baz', 'embedded': {'foo': 'bar'}}}",
            ),
            &ja(
                "{'root': 'array', 'document': 'stdClass', 'array': 'array', 'fieldPaths': {'value': 'array'}}",
            ),
        )
        .unwrap(),
    );
}

/// `provideDocumentsAndExpectedArrays()`.
#[test]
fn testDocumentToArray() {
    let x = || php_array!["x" => 1_i64];
    let foo = || PhpArray::list([Value::from("foo")]);
    let mut cases = CASTS.map(|cast| (cast(x()), x())).to_vec();
    cases.push((packed(foo()), foo()));
    cases.push((bson_array(foo()), foo()));
    for (document, expected) in cases {
        let actual = Value::Array(document_to_array(&document).unwrap());
        assert!(same(&Value::Array(expected), &actual), "{actual:?}");
    }
}

#[test]
fn testDocumentToArrayArgumentTypeCheck() {
    for document in scalars() {
        expect_exception(document_to_array(&document), TYPE_ERROR);
    }
}

#[test]
fn testIsFirstKeyOperator() {
    for cast in CASTS {
        let check = |document| is_first_key_operator(&cast(ja(document))).unwrap();
        assert!(!check("{'y': 1}"));
        assert!(check("{'$set': {'y': 1}}"));
        assert!(!check("[]"));
        assert!(!check("['foo']"));
    }
}

#[test]
fn testIsFirstKeyOperatorArgumentTypeCheck() {
    for document in scalars() {
        expect_exception(is_first_key_operator(&document), TYPE_ERROR);
    }
}

/// `provideTypeMapValues()`.
#[test]
fn testCreateFieldPathTypeMap() {
    for (expected, type_map, field_path) in [
        // No root type
        (
            "{'document': 'array', 'root': 'object'}",
            "{'document': 'array'}",
            "field",
        ),
        // No field path
        (
            "{'root': 'object', 'fieldPaths': {'field': 'array'}}",
            "{'root': 'array'}",
            "field",
        ),
        // Field path exists
        (
            "{'root': 'object', 'fieldPaths': {'field': 'array', 'field.field': 'object'}}",
            "{'root': 'array', 'fieldPaths': {'field': 'object'}}",
            "field",
        ),
        // Nested field path
        (
            "{'root': 'object', 'fieldPaths': {'field': 'object', 'field.nested': 'array'}}",
            "{'root': 'object', 'fieldPaths': {'nested': 'array'}}",
            "field",
        ),
        // Array field path converted to array
        (
            "{'root': 'object', 'array': 'BSONArray', 'fieldPaths': {'field': 'array', 'field.$': 'object', 'field.$.nested': 'array'}}",
            "{'root': 'object', 'array': 'BSONArray', 'fieldPaths': {'nested': 'array'}}",
            "field.$",
        ),
        // Array field path without root key
        (
            "{'root': 'object', 'array': 'BSONArray', 'fieldPaths': {'field': 'array', 'field.$.nested': 'array'}}",
            "{'array': 'BSONArray', 'fieldPaths': {'nested': 'array'}}",
            "field.$",
        ),
    ] {
        assert_equals(
            &j(expected),
            &Value::Array(create_field_path_type_map(&ja(type_map), field_path)),
        );
    }
}

#[test]
fn testIsLastPipelineOperatorWrite() {
    for cast in CASTS {
        let is_write = |stages: &[&str]| {
            let pipeline = PhpArray::list(stages.iter().map(|stage| cast(ja(stage))));
            is_last_pipeline_operator_write(&pipeline).unwrap()
        };
        let (matching, merge) = ("{'$match': {'x': 1}}", "{'$merge': {'into': 'coll'}}");
        let out = "{'$out': {'db': 'db', 'coll': 'coll'}}";
        assert!(is_write(&[merge]));
        assert!(is_write(&[out]));
        assert!(is_write(&[matching, merge]));
        assert!(is_write(&[matching, out]));
        assert!(!is_write(&[matching]));
        assert!(!is_write(&[merge, matching]));
        assert!(!is_write(&[out, matching]));
    }
}

/// `providePipelines()`.
#[test]
fn testIsPipeline() {
    let valid = || {
        PhpArray::list([
            j("{'$match': {'foo': 'bar'}}"),
            object(ja("{'$group': {'_id': 1}}")),
            bson_document(ja("{'$skip': 1}")),
            document(ja("{'$limit': 1}")),
        ])
    };
    let invalid_index = || ja("{'1': {'$group': {'_id': 1}}}");
    let invalid_key = || ja("[{'group': {'_id': 1}}]");
    let dbref = || ja("[{'$ref': 'foo', '$id': 'bar'}]");
    let empty = PhpArray::new;
    let cases = [
        ("valid: array", true, Value::Array(valid())),
        ("valid: Serializable", true, bson_array(valid())),
        ("valid: PackedArray", true, packed(valid())),
        ("invalid type: stdClass", false, object(valid())),
        ("invalid type: Serializable", false, bson_document(valid())),
        ("invalid type: Document", false, document(valid())),
        ("invalid index: array", false, Value::Array(invalid_index())),
        (
            "invalid index: Serializable",
            true,
            bson_array(invalid_index()),
        ),
        (
            "invalid stage key: array",
            false,
            Value::Array(invalid_key()),
        ),
        (
            "invalid stage key: Serializable",
            false,
            bson_array(invalid_key()),
        ),
        (
            "invalid stage key: PackedArray",
            false,
            packed(invalid_key()),
        ),
        ("invalid element type: array", false, j("[[[]]]")),
        (
            "invalid element type: Serializable",
            false,
            bson_array(PhpArray::list([bson_array(empty())])),
        ),
        (
            "invalid element type: PackedArray",
            false,
            packed(ja("[[]]")),
        ),
        ("invalid empty: array", false, Value::Array(empty())),
        ("invalid empty: Serializable", false, bson_array(empty())),
        ("invalid empty: PackedArray", false, packed(empty())),
        ("false positive DBRef: array", true, Value::Array(dbref())),
        (
            "false positive DBRef: Serializable",
            true,
            bson_array(dbref()),
        ),
        ("false positive DBRef: PackedArray", true, packed(dbref())),
        ("invalid DBRef: stdClass", false, object(dbref())),
        ("invalid DBRef: Serializable", false, bson_document(dbref())),
        ("invalid DBRef: Document", false, document(dbref())),
        ("Update document", false, j("{'$set': {'foo': 'bar'}}")),
        (
            "Replacement document with DBRef",
            false,
            j("{'x': {'$ref': 'foo', '$id': 'bar'}}"),
        ),
    ];
    for (name, expected, pipeline) in cases {
        assert_eq!(expected, is_pipeline(&pipeline, false).unwrap(), "{name}");
    }
    for pipeline in [Value::Array(empty()), bson_array(empty()), packed(empty())] {
        assert!(is_pipeline(&pipeline, true).unwrap());
    }
}

/// `provideStagePipelines()`.
#[test]
fn testIsBuilderPipeline() {
    let matching = || stage::r#match(PhpArray::new()).unwrap();
    let limit = || stage::limit(1_i64).unwrap();
    assert!(!is_builder_pipeline(&PhpArray::new()));
    assert!(!is_builder_pipeline(&ja("[{'$match': {'x': 1}}]")));
    assert!(!is_builder_pipeline(&PhpArray::from_iter([(
        1_i64,
        matching()
    )])));
    assert!(is_builder_pipeline(&PhpArray::list([matching(), limit()])));
    assert!(is_builder_pipeline(&PhpArray::list([
        matching(),
        j("{'$limit': 1}")
    ])));
}

/// `provideWriteConcerns()`.
#[test]
fn testIsWriteConcernAcknowledged() {
    for (expected, w, journal) in [
        (true, Value::Int(-3), None),
        (true, Value::Int(-2), None),
        (true, Value::Int(-2), Some(true)),
        (false, Value::Int(-1), None),
        (false, Value::Int(-1), Some(false)),
        (false, Value::Int(0), None),
        (false, Value::Int(0), Some(false)),
        (true, Value::Int(1), None),
        (true, Value::Int(1), Some(false)),
        (true, Value::Int(1), Some(true)),
        (true, Value::from(WriteConcern::MAJORITY), None),
        (true, Value::from("tag"), None),
    ] {
        let write_concern = WriteConcern::new(&w, Some(0), journal).unwrap();
        assert_eq!(
            expected,
            is_write_concern_acknowledged(&write_concern),
            "{write_concern:?}"
        );
    }
}
