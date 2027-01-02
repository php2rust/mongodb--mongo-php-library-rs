//! The classes of PHP's MongoDB extension 2.6.0 (`MongoDB\BSON\*` and
//! `MongoDB\Driver\*`), on the official Rust driver.
//!
//! ```
//! use php2rs_compatibility_tools::value::{PhpArray, Value};
//! use php2rs_ext_mongodb::bson::Document;
//! use php2rs_ext_mongodb::driver::{Manager, Query};
//!
//! let document = Document::from_json(br#"{"name": "Ada", "born": 1815}"#)?;
//! assert_eq!(
//!     document.to_relaxed_extended_json(),
//!     r#"{ "name" : "Ada", "born" : 1815 }"#
//! );
//! # if false {
//!
//! // This part needs a server.
//! let manager = Manager::new(Some("mongodb://127.0.0.1:27017"), &PhpArray::new())?;
//! let query = Query::new(&Value::Array(PhpArray::new()), &PhpArray::new())?;
//! let cursor = manager.execute_query("test.people", &query, &PhpArray::new())?;
//! # }
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/mongodb--mongo-php-library-rs/blob/main/docs/differences.md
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
//!
//! Upstream: none

pub mod bson;
pub mod driver;
pub mod exception;
