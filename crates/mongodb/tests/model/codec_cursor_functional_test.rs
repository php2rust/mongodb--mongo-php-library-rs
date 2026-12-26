//! Upstream: mongodb/mongodb tests/Model/CodecCursorFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value, error_handler};
use php2rs_mongodb_mongodb::codec::DocumentCodecObject;
use php2rs_mongodb_mongodb::model::{CodecCursor, ResultCursor};

use crate::fixtures::test_document_codec;
use crate::support::*;

fn codec_cursor(test: &str) -> Option<CodecCursor> {
    let fixture = functional(test)?;
    let ResultCursor::Driver(cursor) = fixture
        .collection()
        .find(&j("[]"), &PhpArray::new())
        .unwrap()
    else {
        panic!("a cursor without a codec")
    };
    let Value::Object(codec) = test_document_codec() else {
        panic!("an object")
    };
    let codec = codec.downcast_ref::<DocumentCodecObject>().unwrap().clone();
    Some(CodecCursor::from_cursor(cursor, codec).unwrap())
}

#[test]
fn testSetTypeMap() {
    let Some(cursor) = codec_cursor("CodecCursorFunctionalTest::testSetTypeMap") else {
        return;
    };
    let (result, errors) = error_handler::collect(|| cursor.set_type_map(&ja("{'root': 'array'}")));
    result.unwrap();
    assert_eq!(1, errors.len());
    assert_eq!(
        "Discarding type map for MongoDB\\Model\\CodecCursor::setTypeMap",
        errors[0].message.to_string_lossy()
    );
}

#[test]
fn testGetIdReturnTypeWithArgument() {
    let Some(cursor) = codec_cursor("CodecCursorFunctionalTest::testGetIdReturnTypeWithArgument")
    else {
        return;
    };
    assert_instance_of("MongoDB\\BSON\\Int64", &ResultCursor::Codec(cursor).id());
}
