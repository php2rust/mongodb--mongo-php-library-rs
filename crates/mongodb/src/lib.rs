//! An unofficial Rust port of
//! [mongodb/mongodb](https://github.com/mongodb/mongo-php-library) 2.6.0: the
//! MongoDB library of PHP, with collections, the aggregation builder, codecs,
//! change streams and `GridFS`.
//!
//! ```no_run
//! use php2rs_compatibility_tools::php_array;
//! use php2rs_compatibility_tools::value::{PhpArray, Value};
//! use php2rs_mongodb_mongodb::Client;
//!
//! let none = PhpArray::new();
//! let client = Client::new(Some("mongodb://127.0.0.1/"), &none, &none)?;
//! let users = client.get_collection("test", "users", &none)?;
//!
//! let ada = Value::Array(php_array!["name" => "Ada", "born" => 1815]);
//! users.insert_one(&ada, &none)?;
//! let found = users.find_one(&Value::Array(php_array!["name" => "Ada"]), &none)?;
//! assert!(!found.is_null());
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/mongodb--mongo-php-library-rs/blob/main/docs/differences.md
//!
//! Upstream: none

pub mod builder;
mod bulk_write_result;
mod change_stream;
mod client;
mod client_bulk_write;
pub mod codec;
mod collection;
mod database;
mod delete_result;
pub mod exception;
pub mod functions;
pub mod gridfs;
mod insert_many_result;
mod insert_one_result;
pub mod model;
pub mod operation;
mod overrides;
mod psr_log_adapter;
mod settings;
mod update_result;

pub use bulk_write_result::BulkWriteResult;
pub use change_stream::{ChangeStream, ResumeCallable};
pub use client::{BulkWriteArgument, Client};
pub use client_bulk_write::ClientBulkWrite;
pub use collection::Collection;
pub use database::Database;
pub use delete_result::DeleteResult;
pub use insert_many_result::InsertManyResult;
pub use insert_one_result::InsertOneResult;
pub use overrides::{ClientOverrides, CollectionOverrides, DatabaseOverrides};
pub use php2rs_ext_mongodb;
pub use psr_log_adapter::PsrLogAdapter;
pub use update_result::UpdateResult;
