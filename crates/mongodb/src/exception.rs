//! The library's exceptions (`MongoDB\Exception\*`): subclasses of the
//! extension's, with the library's messages.
//!
//! Upstream: mongodb/mongodb src/Exception/Exception.php src/Exception/InvalidArgumentException.php src/Exception/BadMethodCallException.php src/Exception/RuntimeException.php src/Exception/UnexpectedValueException.php src/Exception/UnsupportedException.php src/Exception/UnsupportedValueException.php src/Exception/SearchNotSupportedException.php
//! Upstream: mongodb/mongodb src/Exception/CreateEncryptedCollectionException.php src/Exception/ResumeTokenException.php

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
use php2rs_ext_mongodb::exception::{self as driver, Hierarchy};

use crate::gridfs::exception as gridfs;

/// `MongoDB\Exception\Exception`, the interface of every library
/// exception.
pub const EXCEPTION: &str = "MongoDB\\Exception\\Exception";
/// `MongoDB\Exception\InvalidArgumentException`.
pub const INVALID_ARGUMENT_EXCEPTION: &str = "MongoDB\\Exception\\InvalidArgumentException";
/// `MongoDB\Exception\BadMethodCallException`.
pub const BAD_METHOD_CALL_EXCEPTION: &str = "MongoDB\\Exception\\BadMethodCallException";
/// `MongoDB\Exception\RuntimeException`.
pub const RUNTIME_EXCEPTION: &str = "MongoDB\\Exception\\RuntimeException";
/// `MongoDB\Exception\UnexpectedValueException`.
pub const UNEXPECTED_VALUE_EXCEPTION: &str = "MongoDB\\Exception\\UnexpectedValueException";
/// `MongoDB\Exception\UnsupportedException`.
pub const UNSUPPORTED_EXCEPTION: &str = "MongoDB\\Exception\\UnsupportedException";
/// `MongoDB\Exception\UnsupportedValueException`.
pub const UNSUPPORTED_VALUE_EXCEPTION: &str = "MongoDB\\Exception\\UnsupportedValueException";
/// `MongoDB\Exception\SearchNotSupportedException`.
pub const SEARCH_NOT_SUPPORTED_EXCEPTION: &str = "MongoDB\\Exception\\SearchNotSupportedException";

/// `MongoDB\Exception\ResumeTokenException`.
pub const RESUME_TOKEN_EXCEPTION: &str = "MongoDB\\Exception\\ResumeTokenException";
/// `MongoDB\Exception\CreateEncryptedCollectionException`.
pub const CREATE_ENCRYPTED_COLLECTION_EXCEPTION: &str =
    "MongoDB\\Exception\\CreateEncryptedCollectionException";

/// The library's exception classes and their parents.
pub static HIERARCHY: Hierarchy = &[
    (EXCEPTION, &["Throwable"]),
    (
        INVALID_ARGUMENT_EXCEPTION,
        &[driver::INVALID_ARGUMENT_EXCEPTION, EXCEPTION],
    ),
    (
        BAD_METHOD_CALL_EXCEPTION,
        &["BadMethodCallException", EXCEPTION],
    ),
    (RUNTIME_EXCEPTION, &[driver::RUNTIME_EXCEPTION, EXCEPTION]),
    (
        UNEXPECTED_VALUE_EXCEPTION,
        &[driver::UNEXPECTED_VALUE_EXCEPTION, EXCEPTION],
    ),
    (UNSUPPORTED_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (RESUME_TOKEN_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (CREATE_ENCRYPTED_COLLECTION_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (
        UNSUPPORTED_VALUE_EXCEPTION,
        &[INVALID_ARGUMENT_EXCEPTION, EXCEPTION],
    ),
    (SEARCH_NOT_SUPPORTED_EXCEPTION, &[driver::SERVER_EXCEPTION]),
    (gridfs::CORRUPT_FILE_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (gridfs::FILE_NOT_FOUND_EXCEPTION, &[RUNTIME_EXCEPTION]),
    (gridfs::LOGIC_EXCEPTION, &["LogicException", EXCEPTION]),
    (gridfs::STREAM_EXCEPTION, &[RUNTIME_EXCEPTION]),
];

/// `$class` is `$parent` or a subclass of it, among the library's, the
/// extension's and PHP's exception classes.
pub fn is_a(class: &str, parent: &str) -> bool {
    driver::is_a_in(
        class,
        parent,
        &[HIERARCHY, driver::HIERARCHY, driver::BUILTIN],
    )
}

/// A `MongoDB\Exception\InvalidArgumentException`.
pub fn invalid_argument(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(INVALID_ARGUMENT_EXCEPTION, message, 0)
}

/// A `MongoDB\Exception\UnexpectedValueException`.
pub fn unexpected_value(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(UNEXPECTED_VALUE_EXCEPTION, message, 0)
}

/// A `MongoDB\Exception\RuntimeException`.
pub fn runtime(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(RUNTIME_EXCEPTION, message, 0)
}

/// A `MongoDB\Exception\BadMethodCallException`.
pub fn bad_method_call(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(BAD_METHOD_CALL_EXCEPTION, message, 0)
}

/// `ResumeTokenException::notFound()`.
pub fn resume_token_not_found() -> Thrown {
    Thrown::new(
        RESUME_TOKEN_EXCEPTION,
        "Resume token not found in change document",
        0,
    )
}

/// `ResumeTokenException::invalidType()`.
pub fn resume_token_invalid_type(value: &Value) -> Thrown {
    Thrown::new(
        RESUME_TOKEN_EXCEPTION,
        format!(
            "Expected resume token to have type \"array or object\" but found \"{}\"",
            value.debug_type()
        ),
        0,
    )
}

/// `new CreateEncryptedCollectionException($previous, $encryptedFields)`:
/// `getEncryptedFields()` is the property `encryptedFields`.
pub fn create_encrypted_collection(previous: Thrown, encrypted_fields: PhpArray) -> Thrown {
    Thrown::new(
        CREATE_ENCRYPTED_COLLECTION_EXCEPTION,
        format!(
            "Creating encrypted collection failed due to previous {}: {}",
            previous.class,
            previous.message.to_string_lossy()
        ),
        0,
    )
    .append_previous(previous)
    .with_property("encryptedFields", Value::Array(encrypted_fields))
}

/// `InvalidArgumentException::cannotCombineCodecAndTypeMap()`.
pub fn cannot_combine_codec_and_type_map() -> Thrown {
    invalid_argument("Cannot provide both \"codec\" and \"typeMap\" options")
}

/// `InvalidArgumentException::expectedDocumentOrStringType()`.
pub fn expected_document_or_string_type(name: &str, value: &Value) -> Thrown {
    invalid_argument(format!(
        "Expected {name} to have type \"string\" or \"document\" (array or object) but found \"{}\"",
        value.debug_type()
    ))
}

/// `InvalidArgumentException::expectedDocumentType()`.
pub fn expected_document_type(name: &str, value: &Value) -> Thrown {
    invalid_argument(format!(
        "Expected {name} to have type \"document\" (array or object) but found \"{}\"",
        value.debug_type()
    ))
}

/// `InvalidArgumentException::invalidType()`: `expected` is one type, or
/// several (`"a" or "b"`, `"a", "b", or "c"`).
pub fn invalid_type(name: &str, value: &Value, expected: &[&str]) -> Thrown {
    let expected = match expected {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first, second] => format!("{first}\" or \"{second}"),
        [init @ .., last] => format!("{}\", or \"{last}", init.join("\", \"")),
    };
    invalid_argument(format!(
        "Expected {name} to have type \"{expected}\" but found \"{}\"",
        value.debug_type()
    ))
}

/// `BadMethodCallException::classIsImmutable()`.
pub fn class_is_immutable(class: &str) -> Thrown {
    Thrown::new(
        BAD_METHOD_CALL_EXCEPTION,
        format!("{class} is immutable"),
        0,
    )
}

/// `UnsupportedException::commitQuorumNotSupported()`.
pub fn commit_quorum_not_supported() -> Thrown {
    Thrown::new(
        UNSUPPORTED_EXCEPTION,
        "The \"commitQuorum\" option is not supported by the server executing this operation",
        0,
    )
}

/// `UnsupportedException::hintNotSupported()`.
pub fn hint_not_supported() -> Thrown {
    Thrown::new(
        UNSUPPORTED_EXCEPTION,
        "Hint is not supported by the server executing this operation",
        0,
    )
}

/// `UnsupportedException::readConcernNotSupportedInTransaction()`.
pub fn read_concern_not_supported_in_transaction() -> Thrown {
    Thrown::new(
        UNSUPPORTED_EXCEPTION,
        "Cannot set read concern after starting a transaction. Instead, specify the \"readConcern\" option when starting the transaction.",
        0,
    )
}

/// `UnsupportedException::writeConcernNotSupportedInTransaction()`.
pub fn write_concern_not_supported_in_transaction() -> Thrown {
    Thrown::new(
        UNSUPPORTED_EXCEPTION,
        "Cannot set write concern after starting a transaction. Instead, specify the \"writeConcern\" option when starting the transaction.",
        0,
    )
}

/// `UnsupportedValueException::invalidDecodableValue()`.
pub fn invalid_decodable_value(value: &Value) -> Thrown {
    Thrown::new(
        UNSUPPORTED_VALUE_EXCEPTION,
        format!("Could not decode value of type \"{}\".", value.debug_type()),
        0,
    )
    .with_property("value", value.clone())
}

/// `UnsupportedValueException::invalidEncodableValue()`.
pub fn invalid_encodable_value(value: &Value) -> Thrown {
    Thrown::new(
        UNSUPPORTED_VALUE_EXCEPTION,
        format!("Could not encode value of type \"{}\".", value.debug_type()),
        0,
    )
    .with_property("value", value.clone())
}

/// `SearchNotSupportedException::isSearchNotSupportedError()`: the
/// server's error for a search command or stage without Atlas Search.
pub fn is_search_not_supported_error(exception: &Thrown) -> bool {
    if !is_a(&exception.class, driver::SERVER_EXCEPTION) {
        return false;
    }
    let message = exception.message.to_string_lossy();
    match exception.code {
        31082 | 6_047_401 | 115 | 7_501_001 => true,
        // /^no such (command|cmd): '?(createSearchIndexes|updateSearchIndex|dropSearchIndex)'?$/
        59 => ["no such command: ", "no such cmd: "].iter().any(|prefix| {
            message.strip_prefix(prefix).is_some_and(|name| {
                let name = quoted_name(name);
                [
                    "createSearchIndexes",
                    "updateSearchIndex",
                    "dropSearchIndex",
                ]
                .contains(&name)
            })
        }),
        // /^Unrecognized pipeline stage name: '?\$(listSearchIndexes|search|searchMeta|vectorSearch)'?$/
        40324 => message
            .strip_prefix("Unrecognized pipeline stage name: ")
            .map(quoted_name)
            .and_then(|name| name.strip_prefix('$'))
            .is_some_and(|name| {
                ["listSearchIndexes", "search", "searchMeta", "vectorSearch"].contains(&name)
            }),
        _ => false,
    }
}

/// A name with an optional `'` on each side (`'?name'?`).
fn quoted_name(name: &str) -> &str {
    let name = name.strip_prefix('\'').unwrap_or(name);
    name.strip_suffix('\'').unwrap_or(name)
}

/// `SearchNotSupportedException::create()`.
pub fn search_not_supported(exception: Thrown) -> Thrown {
    let code = exception.code;
    let message = match code {
        31082 | 7_501_001 => exception.message.clone(),
        _ => PhpString::from(
            "Using Atlas Search Database Commands and the $listSearchIndexes aggregation stage requires additional configuration. \
             Please connect to Atlas or an AtlasCLI local deployment to enable. \
             For more information on how to connect, see https://dochub.mongodb.org/core/atlas-cli-deploy-local-reqs",
        ),
    };
    Thrown::new(SEARCH_NOT_SUPPORTED_EXCEPTION, message, code).append_previous(exception)
}

/// The `TypeError` PHP throws for an `array|object` parameter given
/// another type: `function` is e.g.
/// `MongoDB\Operation\Find::__construct`.
pub fn document_argument(
    function: &str,
    position: u8,
    name: &str,
    value: &Value,
) -> Result<(), Thrown> {
    if matches!(value, Value::Array(_) | Value::Object(_)) {
        return Ok(());
    }
    Err(Thrown::new(
        "TypeError",
        format!(
            "{function}(): Argument #{position} (${name}) must be of type object|array, {} given",
            value.debug_type()
        ),
        0,
    ))
}
