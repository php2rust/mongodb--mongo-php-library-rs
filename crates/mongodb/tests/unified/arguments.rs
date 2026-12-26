//! The arguments of the operations.
//!
//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/Util.php

use php2rs_compatibility_tools::value::PhpArray;

use crate::util::{Checked, fail, has_only_keys};

/// The argument names of each operation: the object, the operation and its
/// names, divided by spaces.
const ARGUMENTS: &[(&str, &str, &str)] = &[
    (
        "testRunner",
        "assertCollectionExists",
        "databaseName collectionName",
    ),
    (
        "testRunner",
        "assertCollectionNotExists",
        "databaseName collectionName",
    ),
    (
        "testRunner",
        "assertIndexExists",
        "databaseName collectionName indexName",
    ),
    (
        "testRunner",
        "assertIndexNotExists",
        "databaseName collectionName indexName",
    ),
    ("testRunner", "assertSameLsidOnLastTwoCommands", "client"),
    (
        "testRunner",
        "assertDifferentLsidOnLastTwoCommands",
        "client",
    ),
    (
        "testRunner",
        "assertNumberConnectionsCheckedOut",
        "connections",
    ),
    ("testRunner", "assertSessionDirty", "session"),
    ("testRunner", "assertSessionNotDirty", "session"),
    ("testRunner", "assertSessionPinned", "session"),
    (
        "testRunner",
        "assertSessionTransactionState",
        "session state",
    ),
    ("testRunner", "assertSessionUnpinned", "session"),
    ("testRunner", "createEntities", "entities"),
    ("testRunner", "failPoint", "client failPoint"),
    ("testRunner", "targetedFailPoint", "session failPoint"),
    (
        "testRunner",
        "loop",
        "operations storeErrorsAsEntity storeFailuresAsEntity storeSuccessesAsEntity storeIterationsAsEntity",
    ),
    (
        "Client",
        "clientBulkWrite",
        "models bypassDocumentValidation comment let ordered session verboseResults writeConcern",
    ),
    (
        "Client",
        "createChangeStream",
        "pipeline session fullDocument resumeAfter startAfter startAtOperationTime batchSize collation maxAwaitTimeMS showExpandedEvents",
    ),
    (
        "Client",
        "dropDatabase",
        "comment database session writeConcern",
    ),
    (
        "Client",
        "listDatabaseNames",
        "authorizedDatabases filter maxTimeMS session",
    ),
    (
        "Client",
        "listDatabases",
        "authorizedDatabases filter maxTimeMS session",
    ),
    (
        "Database",
        "aggregate",
        "pipeline session allowDiskUse batchSize bypassDocumentValidation collation comment explain hint let maxAwaitTimeMS maxTimeMS",
    ),
    (
        "Database",
        "createChangeStream",
        "pipeline session fullDocument resumeAfter startAfter startAtOperationTime batchSize collation maxAwaitTimeMS showExpandedEvents",
    ),
    (
        "Database",
        "createCollection",
        "collection session capped changeStreamPreAndPostImages clusteredIndex collation expireAfterSeconds indexOptionDefaults max maxTimeMS pipeline size storageEngine timeseries validationAction validationLevel validator viewOn",
    ),
    ("Database", "dropCollection", "collection session"),
    (
        "Database",
        "listCollectionNames",
        "authorizedCollections filter maxTimeMS session",
    ),
    (
        "Database",
        "listCollections",
        "authorizedCollections filter maxTimeMS session",
    ),
    (
        "Database",
        "modifyCollection",
        "collection changeStreamPreAndPostImages index validator",
    ),
    (
        "Database",
        "runCommand",
        "command commandName readPreference session",
    ),
    (
        "Collection",
        "aggregate",
        "pipeline session allowDiskUse batchSize bypassDocumentValidation collation comment explain hint let maxAwaitTimeMS maxTimeMS",
    ),
    (
        "Collection",
        "bulkWrite",
        "let requests session ordered bypassDocumentValidation comment",
    ),
    (
        "Collection",
        "createChangeStream",
        "pipeline session fullDocument fullDocumentBeforeChange resumeAfter startAfter startAtOperationTime batchSize collation maxAwaitTimeMS comment showExpandedEvents",
    ),
    (
        "Collection",
        "createFindCursor",
        "filter session allowDiskUse allowPartialResults batchSize collation comment cursorType hint limit max maxAwaitTimeMS maxTimeMS min noCursorTimeout projection returnKey showRecordId skip sort",
    ),
    (
        "Collection",
        "createIndex",
        "keys comment commitQuorum maxTimeMS name session unique",
    ),
    ("Collection", "createSearchIndex", "model"),
    ("Collection", "createSearchIndexes", "models"),
    ("Collection", "dropIndex", "name session maxTimeMS comment"),
    (
        "Collection",
        "dropIndexes",
        "session maxTimeMS comment writeConcern",
    ),
    (
        "Collection",
        "count",
        "filter session collation hint limit maxTimeMS skip comment",
    ),
    (
        "Collection",
        "countDocuments",
        "filter session limit skip collation hint maxTimeMS comment",
    ),
    (
        "Collection",
        "estimatedDocumentCount",
        "session maxTimeMS comment",
    ),
    (
        "Collection",
        "deleteMany",
        "let filter session collation hint comment",
    ),
    (
        "Collection",
        "deleteOne",
        "let filter session collation hint comment",
    ),
    (
        "Collection",
        "findOneAndDelete",
        "let filter session projection arrayFilters bypassDocumentValidation collation hint maxTimeMS new sort update upsert comment",
    ),
    (
        "Collection",
        "distinct",
        "fieldName filter session collation maxTimeMS comment hint",
    ),
    ("Collection", "drop", "session comment"),
    ("Collection", "dropSearchIndex", "name"),
    (
        "Collection",
        "find",
        "let filter session allowDiskUse allowPartialResults batchSize collation comment cursorType hint limit max maxAwaitTimeMS maxTimeMS min noCursorTimeout projection returnKey showRecordId skip sort",
    ),
    (
        "Collection",
        "findOne",
        "let filter session allowDiskUse allowPartialResults batchSize collation comment cursorType hint max maxAwaitTimeMS maxTimeMS min noCursorTimeout projection returnKey showRecordId skip sort",
    ),
    (
        "Collection",
        "findOneAndReplace",
        "let returnDocument filter replacement session projection upsert arrayFilters bypassDocumentValidation collation hint maxTimeMS new remove sort comment",
    ),
    ("Collection", "rename", "to comment dropTarget"),
    (
        "Collection",
        "replaceOne",
        "let filter replacement session upsert arrayFilters bypassDocumentValidation collation hint comment sort",
    ),
    (
        "Collection",
        "findOneAndUpdate",
        "let returnDocument filter update session upsert projection remove arrayFilters bypassDocumentValidation collation hint maxTimeMS sort comment",
    ),
    (
        "Collection",
        "updateMany",
        "let filter update session upsert arrayFilters bypassDocumentValidation collation hint comment",
    ),
    (
        "Collection",
        "updateOne",
        "let filter update session upsert arrayFilters bypassDocumentValidation collation hint comment sort",
    ),
    ("Collection", "updateSearchIndex", "name definition"),
    (
        "Collection",
        "insertMany",
        "documents session ordered bypassDocumentValidation comment",
    ),
    (
        "Collection",
        "insertOne",
        "document session bypassDocumentValidation comment",
    ),
    ("Collection", "listIndexes", "session maxTimeMS comment"),
    ("Collection", "listSearchIndexes", "name aggregationOptions"),
    (
        "Collection",
        "mapReduce",
        "map reduce out session bypassDocumentValidation collation finalize jsMode limit maxTimeMS query scope sort verbose comment",
    ),
    ("ChangeStream", "iterateUntilDocumentOrError", ""),
    ("Cursor", "close", ""),
    ("Cursor", "iterateUntilDocumentOrError", ""),
    ("Session", "abortTransaction", ""),
    ("Session", "commitTransaction", ""),
    ("Session", "endSession", ""),
    (
        "Session",
        "startTransaction",
        "maxCommitTimeMS readConcern readPreference writeConcern",
    ),
    (
        "Session",
        "withTransaction",
        "callback maxCommitTimeMS readConcern readPreference writeConcern",
    ),
    ("Bucket", "delete", "id"),
    ("Bucket", "deleteByName", "filename"),
    ("Bucket", "downloadByName", "filename revision"),
    ("Bucket", "download", "id"),
    ("Bucket", "rename", "id newFilename"),
    ("Bucket", "renameByName", "filename newFilename"),
    (
        "Bucket",
        "uploadWithId",
        "id filename source chunkSizeBytes disableMD5 metadata",
    ),
    (
        "Bucket",
        "upload",
        "filename source chunkSizeBytes disableMD5 metadata",
    ),
];

/// `Util::assertArgumentsBySchema($executingObjectName, $operation, $args)`.
pub fn check_arguments(object: &str, operation: &str, arguments: &PhpArray) -> Checked {
    let found = ARGUMENTS
        .iter()
        .find(|(class, name, _)| *class == object && *name == operation);
    let Some((_, _, names)) = found else {
        return fail(format!("{object} has no operation \"{operation}\""));
    };
    has_only_keys(arguments, &names.split_whitespace().collect::<Vec<_>>())
}
