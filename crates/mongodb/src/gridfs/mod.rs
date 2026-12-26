//! `GridFS` (`MongoDB\GridFS\*`): files of any size in two collections, read
//! and written through PHP streams.
//!
//! [`Bucket`] is the public API. [`CollectionWrapper`], [`ReadableStream`]
//! and [`WritableStream`] are internal in PHP too; they are public so that
//! a context resolver can be written
//! ([`StreamWrapper::set_context_resolver`]).
//!
//! Upstream: none

mod bucket;
mod collection_wrapper;
pub mod exception;
mod readable_stream;
mod stream_wrapper;
mod writable_stream;

pub use bucket::Bucket;
pub use collection_wrapper::CollectionWrapper;
pub use readable_stream::ReadableStream;
pub use stream_wrapper::{ContextResolver, StreamWrapper};
pub use writable_stream::WritableStream;

/// `DEFAULT_CHUNK_SIZE_BYTES`: 255 KiB.
const DEFAULT_CHUNK_SIZE_BYTES: i64 = 261_120;
