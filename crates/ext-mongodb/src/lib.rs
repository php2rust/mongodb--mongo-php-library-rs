//! PHP's ext-mongodb on the official Rust driver.
//!
//! Upstream: none
//!
//! mongodb/mongodb calls the classes of PHP's MongoDB extension: the BSON
//! types (`MongoDB\BSON\*`) and the driver (`MongoDB\Driver\*`). The
//! extension wraps libmongoc and libbson; here the official Rust driver
//! (`mongodb`) and its `bson` crate do that work, and this crate gives
//! their results the extension's PHP shape: the classes and their
//! properties, the type maps that decode BSON into PHP values, the
//! encoding of PHP values into BSON, and the exception classes and
//! messages. Behaviour is recorded from PHP 8.4.27 with ext-mongodb 2.6.0
//! against a MongoDB 7.0 server.

pub mod bson;
pub mod driver;
pub mod exception;

pub use mongodb;
