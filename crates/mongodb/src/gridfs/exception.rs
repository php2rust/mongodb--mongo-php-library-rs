//! The `GridFS` exceptions (`MongoDB\GridFS\Exception\*`).
//!
//! Upstream: mongodb/mongodb src/GridFS/Exception/CorruptFileException.php src/GridFS/Exception/FileNotFoundException.php src/GridFS/Exception/LogicException.php src/GridFS/Exception/StreamException.php

use php2rs_compatibility_tools::value::stream::{Resource, stream_get_meta_data};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value, ops};
use php2rs_ext_mongodb::bson::Document;

use super::CollectionWrapper;

/// `MongoDB\GridFS\Exception\CorruptFileException`.
pub const CORRUPT_FILE_EXCEPTION: &str = "MongoDB\\GridFS\\Exception\\CorruptFileException";
/// `MongoDB\GridFS\Exception\FileNotFoundException`.
pub const FILE_NOT_FOUND_EXCEPTION: &str = "MongoDB\\GridFS\\Exception\\FileNotFoundException";
/// `MongoDB\GridFS\Exception\LogicException`.
pub const LOGIC_EXCEPTION: &str = "MongoDB\\GridFS\\Exception\\LogicException";
/// `MongoDB\GridFS\Exception\StreamException`.
pub const STREAM_EXCEPTION: &str = "MongoDB\\GridFS\\Exception\\StreamException";

/// A `CorruptFileException`.
pub fn corrupt_file(message: impl Into<PhpString>) -> Thrown {
    Thrown::new(CORRUPT_FILE_EXCEPTION, message, 0)
}

/// `CorruptFileException::invalidChunkData()`.
pub fn invalid_chunk_data(chunk_index: i64) -> Thrown {
    corrupt_file(format!("Invalid data found for index \"{chunk_index}\""))
}

/// `CorruptFileException::missingChunk()`.
pub fn missing_chunk(expected_index: i64) -> Thrown {
    corrupt_file(format!("Chunk not found for index \"{expected_index}\""))
}

/// `CorruptFileException::unexpectedIndex()`.
pub fn unexpected_index(index: i64, expected_index: i64) -> Thrown {
    corrupt_file(format!(
        "Expected chunk to have index \"{expected_index}\" but found \"{index}\""
    ))
}

/// `CorruptFileException::unexpectedSize()`.
pub fn unexpected_size(size: i64, expected_size: i64) -> Thrown {
    corrupt_file(format!(
        "Expected chunk to have size \"{expected_size}\" but found \"{size}\""
    ))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// `FileNotFoundException::byFilename()`.
pub fn not_found_by_filename(filename: &[u8]) -> Thrown {
    let filename = text(filename);
    Thrown::new(
        FILE_NOT_FOUND_EXCEPTION,
        format!("File with name \"{filename}\" not found"),
        0,
    )
}

/// `FileNotFoundException::byFilenameAndRevision()`.
pub fn not_found_by_filename_and_revision(
    filename: &[u8],
    revision: i64,
    namespace: &[u8],
) -> Thrown {
    let (filename, namespace) = (text(filename), text(namespace));
    Thrown::new(
        FILE_NOT_FOUND_EXCEPTION,
        format!(
            "File with name \"{filename}\" and revision \"{revision}\" not found in \"{namespace}\""
        ),
        0,
    )
}

/// `Document::fromPHP(['_id' => $id])->toRelaxedExtendedJSON()`.
pub(super) fn id_json(id: &Value) -> Result<String, Thrown> {
    let document = PhpArray::from_iter([("_id", id.clone())]);
    Ok(Document::from_php(&Value::Array(document))?.to_relaxed_extended_json())
}

/// `FileNotFoundException::byId()`, or what the encoding of the ID throws.
pub fn not_found_by_id(id: &Value, namespace: &str) -> Thrown {
    match id_json(id) {
        Ok(json) => Thrown::new(
            FILE_NOT_FOUND_EXCEPTION,
            format!("File \"{json}\" not found in \"{namespace}\""),
            0,
        ),
        Err(thrown) => thrown,
    }
}

fn logic(message: String) -> Thrown {
    Thrown::new(LOGIC_EXCEPTION, message, 0)
}

/// `LogicException::bucketAliasNotRegistered()`.
pub fn bucket_alias_not_registered(alias: &[u8]) -> Thrown {
    let alias = text(alias);
    logic(format!(
        "GridFS stream wrapper has no bucket alias: \"{alias}\""
    ))
}

/// `LogicException::invalidContext()`.
pub fn invalid_context(context: &Value) -> Thrown {
    logic(format!(
        "Expected \"gridfs\" stream context to have type \"array\" but found \"{}\"",
        context.debug_type()
    ))
}

/// `LogicException::invalidContextCollectionWrapper()`.
pub fn invalid_context_collection_wrapper(value: &Value) -> Thrown {
    logic(format!(
        "Expected \"collectionWrapper\" in \"gridfs\" stream context to have type \"{}\" but found \"{}\"",
        CollectionWrapper::CLASS,
        value.debug_type()
    ))
}

/// `LogicException::openModeNotSupported()`.
pub fn open_mode_not_supported(mode: &[u8]) -> Thrown {
    let mode = text(mode);
    logic(format!(
        "Mode \"{mode}\" is not supported by \"gridfs://\" files. Use one of \"r\", \"rb\", \"w\", or \"wb\"."
    ))
}

/// `LogicException::renamePathMismatch()`.
pub fn rename_path_mismatch(from: &[u8], to: &[u8]) -> Thrown {
    let (from, to) = (text(from), text(to));
    logic(format!(
        "Cannot rename \"{from}\" to \"{to}\" because they are not in the same GridFS bucket."
    ))
}

/// `stream_get_meta_data($stream)['uri']`.
fn uri(stream: &Resource) -> Result<String, Thrown> {
    Ok(stream_get_meta_data(stream)?
        .get(&Key::from("uri"))
        .and_then(|uri| ops::to_string(uri).ok())
        .map_or_else(String::new, |uri| uri.to_string_lossy().into_owned()))
}

fn stream_failed(message: impl FnOnce() -> Result<String, Thrown>) -> Thrown {
    match message() {
        Ok(message) => Thrown::new(STREAM_EXCEPTION, message, 0),
        Err(thrown) => thrown,
    }
}

/// `StreamException::downloadFromFilenameFailed()`.
pub fn download_from_filename_failed(
    filename: &str,
    source: &Resource,
    destination: &Resource,
) -> Thrown {
    stream_failed(|| {
        Ok(format!(
            "Downloading file from \"{}\" to \"{}\" failed. GridFS filename: \"{filename}\"",
            uri(source)?,
            uri(destination)?
        ))
    })
}

/// `StreamException::downloadFromIdFailed()`.
pub fn download_from_id_failed(id: &Value, source: &Resource, destination: &Resource) -> Thrown {
    stream_failed(|| {
        let id = id_json(id)?;
        Ok(format!(
            "Downloading file from \"{}\" to \"{}\" failed. GridFS identifier: \"{id}\"",
            uri(source)?,
            uri(destination)?
        ))
    })
}

/// `StreamException::uploadFailed()`.
pub fn upload_failed(filename: &str, source: &Resource, destination_uri: &str) -> Thrown {
    stream_failed(|| {
        Ok(format!(
            "Uploading file from \"{}\" to \"{destination_uri}\" failed. GridFS filename: \"{filename}\"",
            uri(source)?
        ))
    })
}
