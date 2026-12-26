//! The aggregation builder (`MongoDB\Builder`): factories for pipeline
//! stages, expressions, accumulators, queries, search and update
//! operators, and the encoder that turns them into BSON documents.
//!
//! ```
//! use php2rs_compatibility_tools::php_array;
//! use php2rs_mongodb_mongodb::builder::{BuilderEncoder, Pipeline, expression, query, stage};
//! use php2rs_mongodb_mongodb::codec::Encoder;
//!
//! let pipeline = Pipeline::new(&php_array![
//!     stage::r#match(php_array!["author" => "dave"])?,
//!     stage::add_fields(php_array!["total" => expression::add(php_array!["$a", 1])?])?,
//!     stage::limit(1)?,
//! ])?;
//! let encoded = BuilderEncoder::new().encode(&pipeline)?;
//! # let _ = (encoded, query::eq(1)?);
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! Each factory function takes all parameters of the PHP method in order:
//! an optional parameter that is not given is [`Optional::Undefined`], and
//! a variadic parameter is one [`PhpArray`] with integer keys for the
//! positional arguments and names for the named arguments.
//!
//! [`PhpArray`]: php2rs_compatibility_tools::value::PhpArray
//!
//! Upstream: none

pub mod accumulator;
mod encoder;
pub mod expression;
mod field_path;
mod operator;
mod operators;
mod pipeline;
pub mod query;
pub mod search;
pub mod stage;
mod types;
pub mod update;
pub mod variable;
mod window;

pub use encoder::BuilderEncoder;
pub use field_path::FieldPath;
pub use operator::{Argument, Arguments, Operator};
pub use pipeline::{Pipeline, UpdatePipeline};
pub use query::{CombinedFieldQuery, QueryObject};
pub use stage::FluentPipelineFactory;
pub use types::{Optional, Sort, TimeUnit, instance_of};
pub use update::Update;
pub use window::OutputWindow;
