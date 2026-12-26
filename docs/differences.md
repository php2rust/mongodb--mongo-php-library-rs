# Differences from PHP

This is the list of the known differences between `php2rs-mongodb-mongodb` and
`mongodb/mongodb` 2.6.0, and between `php2rs-ext-mongodb` and the PHP extension
ext-mongodb 2.6.0. Each one has its reason, and the test that fixes the behaviour of the
port where there is one.

Review: the ported code and tests compared with the PHP source on 2026-12-26. The tests ran
on MongoDB 7.0 and 8.0, and MongoDB's shared test files (the unified test format) too. The
recorded data in `crates/*/tests/data` comes from PHP 8.4.27 with ext-mongodb 2.6.0.
Approved by the owner on 2026-12-26.

In this list, "libmongoc" is the C library in the PHP extension, and "the Rust driver" is the
official crate `mongodb` 3.11.

## mongodb/mongodb

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Client-side encryption (`autoEncryption`, `ClientEncryption`) works when the extension has libmongocrypt. | The behaviour of an extension without libmongocrypt: the same exceptions. The options are checked as in PHP. | libmongocrypt is a separate C library. The 58 tests that need it are `n/a` in `parity/mongodb/mongodb.tsv`. | `driver_options_test.rs`, `auto_encryption_options_test.rs` |
| 2 | An operation runs on a `Server`: `$operation->execute($server)`. | It takes a `Manager`: `execute(&manager)`. `Server::manager()` gives a manager that uses only that server. | One type has all the execute methods. | `aggregate_functional_test.rs` |
| 3 | `listIndexes()`, `listCollections()`, `listDatabases()` and the methods for their names give iterators. | They give a `Vec`. | PHP reads all the results before it gives the iterator too. | `list_indexes_functional_test.rs`, `list_collections_functional_test.rs` |
| 4 | Codecs and encoders are objects that implement PHP interfaces. | They are Rust traits. An option or a value holds them in a wrapper object (`DocumentCodecObject`, `EncoderObject`). | A PHP value in Rust cannot hold a trait without a wrapper. | `codec_collection_functional_test.rs` |
| 5 | A class of the project can implement the builder's `OperatorInterface` and be a part of a pipeline. | The builder encodes only its own operators. | The operators are data in the port, not classes. | None |
| 6 | `keyVaultClient` can be a `Client` or a `Manager`. | It is a `Manager`. `Client::manager()` gives it. | A `Client` is not a PHP value in the port. | `auto_encryption_options_test.rs::testFromArray` |
| 7 | Loggers (`add_logger()`), global subscribers, and the aliases of the GridFS stream wrapper belong to the PHP request. | They belong to the thread. | A Rust program has many threads and no request. | `psr_log_adapter_test.rs`, `stream_wrapper_functional_test.rs` |
| 8 | An exception of a GridFS stream that closes at the end of the script is an error of PHP. | A stream that is dropped without `fclose()` loses its exception. | Rust's `Drop` cannot return an error. | None |
| 9 | The message of a `TypeError` ends with ", called in FILE on line N". | It does not have this part. | A Rust function does not know the file of its caller in PHP. | None |
| 27 | A project can extend `Client`, `Database`, `Collection` and `Bucket`, and override all their methods. | `with_overrides()` replaces the methods of `ClientOverrides`, `DatabaseOverrides` and `CollectionOverrides`: not `aggregate()`, `explain()`, `watch()`, `bulkWrite()` of a client, and the methods that only give a property. A `Bucket` can get other collections (`with_collections()`). | Rust has no class inheritance. | `overrides_test.rs` |

## ext-mongodb

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 10 | A document can hold a key two times. | It keeps the last value. | The `bson` crate has a map of keys. | None |
| 11 | A write command can have 48 MB of documents. | At most 16 MB. More documents take more commands. The result is the same. | The Rust driver cannot send the documents of a command separately (as a document sequence). | `bulk_write_functional_test.rs` |
| 12 | A write that is not acknowledged (`w: 0`) has no session and does not wait. | The Rust driver sends a session id and waits for the answer. The port ignores the answer, and does not show the session id to the subscribers. | The Rust driver's `runCommand` always waits. | `driver_test.rs::unacknowledged_writes` |
| 13 | On one server (a URI with one host and no `replicaSet`), only `executeCommand()`, `executeReadCommand()` and `executeQuery()` send `$readPreference`. | The write methods send `primaryPreferred` too. The server ignores it for writes. | The Rust driver adds it to each command. | `driver_test.rs::read_preference_of_a_single_server` |
| 14 | A command on a given server of a replica set with more than one server sends the read preference of the caller. | It sends `primaryPreferred`. | The Rust driver has no read preference for a server that a function selects. | None |
| 15 | Subscribers get each event at the moment of the event. | They get the events of a command after the command ended. The order is the same. | The Rust driver gives the events on its own threads. PHP values cannot change threads safely. | `driver_test.rs::command_events` |
| 16 | `SDAMSubscriber` gets the events about servers. | Not ported. | mongodb/mongodb does not use it. | None |
| 17 | A `LogSubscriber` gets each message of libmongoc. | It gets the messages that the port writes with `mongoc_log()`, and the ones for hosts that are not MongoDB servers (Cosmos DB, DocumentDB). | There is no libmongoc. | `psr_log_adapter_test.rs` |
| 18 | The URI option `socketTimeoutMS` closes a slow connection. | An exception: the option is not supported. | The Rust driver does not have it. | None. One unified test is skipped for this. |
| 19 | `serverSelectionTryOnce` stops the selection after one try. | It has no effect. `serverSelectionTimeoutMS` applies. | The Rust driver does not have it. | None |
| 20 | The messages for URIs that are not valid come from libmongoc. | The start is the same (`Failed to parse MongoDB URI: '...'.`). The reason is in the words of the Rust driver. | The Rust driver reads the URI. | None |
| 21 | `commitTransaction()` and `abortTransaction()` do not run again after the overload error 462 if `retryWrites` is off. | They run again. | The Rust driver does this. | None. `retry_test.rs` does not compare these cases. |
| 22 | The error 91 of `commitTransaction()` without labels stays without labels. | It gets the label `UnknownTransactionCommitResult`. | The Rust driver adds it. | None. `retry_test.rs` does not compare these cases. |
| 23 | The first command of a transaction runs again after the overload error 462 if its own retry option (`retryReads` or `retryWrites`) is on. | It runs again only if the two options are on. | The Rust driver does this. | None. `retry_test.rs` does not compare these cases. |
| 24 | A session of a sharded cluster can show its server (`Session::getServer()`). | The Rust driver selects the server. `Session::getServer()` gives `null`. | The Rust driver does not tell the server. | None. The tests that need a sharded cluster do not run. |
| 25 | `killCursors` of a cursor has the session id of the cursor. | It has another session id. | The Rust driver selects the session for this command. | None |
| 26 | The session of a command that ended is free for the next command. | It is free a moment later. The next command can get a new session id. | The Rust driver gives sessions back on another thread. | `unified_spec_test.rs::testSessions` waits 5 ms between two operations. |
