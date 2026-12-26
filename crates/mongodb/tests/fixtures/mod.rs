//! The codecs and documents of the upstream tests.
//!
//! Upstream: mongodb/mongodb tests/Fixtures/Codec/TestDocumentCodec.php tests/Fixtures/Document/TestNestedObject.php tests/Fixtures/Document/TestObject.php

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::Document;
use php2rs_mongodb_mongodb::codec::{Decoder, DocumentCodec, DocumentCodecObject, Encoder};
use php2rs_mongodb_mongodb::exception;

use crate::support::*;

/// `TestObject`, with its `TestNestedObject`.
#[derive(Debug, Clone)]
pub struct TestObject {
    pub id: i64,
    pub foo: String,
    pub decoded: bool,
}

/// `TestNestedObject`.
#[derive(Debug)]
struct TestNestedObject(String);

impl PhpObject for TestNestedObject {
    fn class(&self) -> &'static str {
        "MongoDB\\Tests\\Fixtures\\Document\\TestNestedObject"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([("foo", Value::from(self.0.as_str()))])
    }
}

impl PhpObject for TestObject {
    fn class(&self) -> &'static str {
        "MongoDB\\Tests\\Fixtures\\Document\\TestObject"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::from_iter([
            ("id", Value::Int(self.id)),
            ("x", Value::new_object(TestNestedObject(self.foo.clone()))),
            ("decoded", Value::Bool(self.decoded)),
        ])
    }
}

impl TestObject {
    /// `TestObject::createDocument($id)`.
    pub fn document(id: i64) -> Value {
        document(jav("{'_id': '?0', 'x': {'foo': 'bar'}}", &[Value::Int(id)]))
    }

    /// `TestObject::createForFixture($id)`.
    pub fn fixture(id: i64) -> Self {
        Self {
            id,
            foo: "bar".to_owned(),
            decoded: false,
        }
    }

    /// `TestObject::createDecodedForFixture($id)`.
    pub fn decoded(id: i64) -> Self {
        Self {
            decoded: true,
            ..Self::fixture(id)
        }
    }

    /// `$object->x->foo = $foo`.
    #[must_use]
    pub fn with_foo(self, foo: &str) -> Self {
        Self {
            foo: foo.to_owned(),
            ..self
        }
    }

    /// The object as a PHP value.
    pub fn object(self) -> Value {
        Value::new_object(self)
    }
}

/// `TestDocumentCodec`.
struct TestDocumentCodec;

/// `new TestDocumentCodec()`.
pub fn test_document_codec() -> Value {
    DocumentCodecObject::new(
        "MongoDB\\Tests\\Fixtures\\Codec\\TestDocumentCodec",
        TestDocumentCodec,
    )
    .object()
}

fn as_document(value: &Value) -> Option<&Document> {
    value.as_object()?.downcast_ref()
}

impl Decoder for TestDocumentCodec {
    fn can_decode(&self, value: &Value) -> bool {
        as_document(value).is_some()
    }

    fn decode(&self, value: &Value) -> Result<Value, Thrown> {
        let document =
            as_document(value).ok_or_else(|| exception::invalid_decodable_value(value))?;
        let id = document.get("_id")?;
        let x = document.get("x")?;
        let foo = as_document(&x).unwrap().get("foo")?;
        Ok(TestObject {
            id: ops::to_int(&id),
            foo: ops::to_string(&foo)?.to_string_lossy().into_owned(),
            decoded: true,
        }
        .object())
    }
}

impl Encoder for TestDocumentCodec {
    fn can_encode(&self, value: &Value) -> bool {
        value
            .as_object()
            .is_some_and(|object| object.downcast_ref::<TestObject>().is_some())
    }

    fn encode(&self, value: &Value) -> Result<Value, Thrown> {
        let object = value
            .as_object()
            .and_then(|object| object.downcast_ref::<TestObject>())
            .ok_or_else(|| exception::invalid_encodable_value(value))?;
        let x = document(PhpArray::from_iter([(
            Key::from("foo"),
            Value::from(object.foo.as_str()),
        )]));
        Ok(document(jav(
            "{'_id': '?0', 'x': '?1', 'encoded': true}",
            &[Value::Int(object.id), x],
        )))
    }
}

impl DocumentCodec for TestDocumentCodec {}
