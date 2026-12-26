//! Copies from a stream to `GridFS`, and back.
//!
//! After `examples/gridfs_upload.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;

use php2rs_compatibility_tools::value::stream::{
    Resource, StreamError, fclose, fopen_with_context, fwrite, rewind, stream_get_contents,
};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, ops, php_array};
use php2rs_mongodb_mongodb::Client;

/// A stream in memory.
fn memory_stream() -> Result<Resource, StreamError> {
    let failed = || Thrown::new("RuntimeException", "No memory stream", 0);
    Ok(fopen_with_context(b"php://temp", b"w+", None)?.ok_or_else(failed)?)
}

/// Runs the example. `print` gets each line of the output.
pub fn run(print: fn(&str)) -> Result<(), StreamError> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    // The MD5 value is deprecated: without it, uploads are faster.
    let bucket = client
        .get_database("test", &none)?
        .get_grid_fs_bucket(&php_array!["disableMD5" => true])?;

    // Any stream can be the source.
    let stream = memory_stream()?;
    fwrite(&stream, b"Hello world!")?;
    rewind(&stream)?;
    let id = bucket.upload_from_stream("hello.txt", &Value::Resource(stream.clone()), &none)?;
    print(&format!("Inserted file with ID: {}", ops::to_string(&id)?));
    fclose(&stream)?;

    // Copies the file to a stream in memory, one chunk after the other.
    let stream = memory_stream()?;
    bucket.download_to_stream_by_name("hello.txt", &Value::Resource(stream.clone()), &none)?;
    rewind(&stream)?;
    let contents = stream_get_contents(&stream, None, -1)?.unwrap_or_default();
    print(&format!("File contents: {}", contents.to_string_lossy()));

    bucket.delete(&id)?;
    print(&format!("Deleted file with ID: {}", ops::to_string(&id)?));
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), StreamError> {
    run(|line| println!("{line}"))
}
