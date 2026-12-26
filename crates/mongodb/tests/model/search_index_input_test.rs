//! Upstream: mongodb/mongodb tests/Model/SearchIndexInputTest.php

use php2rs_compatibility_tools::value::{PhpArray, php_array};
use php2rs_ext_mongodb::bson::SERIALIZABLE;
use php2rs_mongodb_mongodb::model::SearchIndexInput;

use crate::support::*;

const DEFINITION: &str = "{'mapping': {'dynamic': true}}";

#[test]
fn testConstructorIndexDefinitionMustBeDefined() {
    expect_exception_message(
        SearchIndexInput::new(PhpArray::new()),
        INVALID_ARGUMENT,
        "Required \"definition\" document is missing from search index specification",
    );
}

#[test]
fn testConstructorIndexDefinitionMustBeADocument() {
    for definition in invalid_document_values(false) {
        expect_exception_message(
            SearchIndexInput::new(php_array!["definition" => definition]),
            INVALID_ARGUMENT,
            "Expected \"definition\" option to have type \"document\"",
        );
    }
}

#[test]
fn testConstructorShouldRequireNameToBeString() {
    for name in invalid_string_values(false) {
        expect_exception_message(
            SearchIndexInput::new(php_array!["definition" => j(DEFINITION), "name" => name]),
            INVALID_ARGUMENT,
            "Expected \"name\" option to have type \"string\"",
        );
    }
}

#[test]
fn testConstructorShouldRequireTypeToBeString() {
    for index_type in invalid_string_values(false) {
        expect_exception_message(
            SearchIndexInput::new(php_array!["definition" => j(DEFINITION), "type" => index_type]),
            INVALID_ARGUMENT,
            "Expected \"type\" option to have type \"string\"",
        );
    }
}

#[test]
fn testBsonSerialization() {
    let index = php_array!["name" => "my_search", "definition" => j(DEFINITION)];
    let input = SearchIndexInput::new(index.clone()).unwrap();
    assert_instance_of(SERIALIZABLE, &input.clone().object());
    assert_equals(&object(index), &input.bson_serialize());
}
