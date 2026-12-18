//! Rust port of [mongodb/mongodb](https://github.com/mongodb/mongo-php-library),
//! the MongoDB PHP library: the parts doctrine/mongodb-odm and
//! zenstruck/foundry use.
//!
//! Upstream: none

mod bulk_write_result;
mod client;
mod collection;
mod database;
mod delete_result;
pub mod exception;
pub mod functions;
mod insert_many_result;
mod insert_one_result;
pub mod model;
pub mod operation;
mod update_result;

pub use bulk_write_result::BulkWriteResult;
pub use client::Client;
pub use collection::Collection;
pub use database::Database;
pub use delete_result::DeleteResult;
pub use ext_mongodb;
pub use insert_many_result::InsertManyResult;
pub use insert_one_result::InsertOneResult;
pub use update_result::UpdateResult;
