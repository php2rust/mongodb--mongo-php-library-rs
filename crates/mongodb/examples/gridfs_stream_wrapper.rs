//! `GridFS` files by name, with the functions for files: a bucket gets an
//! alias, and `gridfs://<alias>/<filename>` is the file. The alias belongs
//! to the thread.
//!
//! After `examples/gridfs_stream_wrapper.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;

use php2rs_compatibility_tools::value::stream::{Resource, StreamError, stream_context_create};
use php2rs_compatibility_tools::value::stream_files::{file_exists, file_put_contents};
use php2rs_compatibility_tools::value::stream_wrapper::file_get_contents;
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use php2rs_mongodb_mongodb::Client;

const FILE: &[u8] = b"gridfs://mybucket/hello.txt";

fn exists() -> Result<&'static str, StreamError> {
    Ok(if file_exists(FILE)? { "yes" } else { "no" })
}

fn read(context: Option<&Resource>) -> Result<String, StreamError> {
    let contents = file_get_contents(FILE, context, 0, None)?.unwrap_or_default();
    Ok(contents.to_string_lossy().into_owned())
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
    bucket.drop()?;
    bucket.register_global_stream_wrapper_alias("mybucket")?;

    print(&format!("File exists: {}", exists()?));
    print("Writing file");
    file_put_contents(FILE, b"Hello, GridFS!", 0, None)?;
    print(&format!("File exists: {}", exists()?));
    print(&format!("Reading file: {}", read(None)?));
    print("Writing new version of the file");
    file_put_contents(FILE, b"Hello, GridFS! (v2)", 0, None)?;
    print(&format!("Reading new version of the file: {}", read(None)?));
    let context = stream_context_create(&php_array!["gridfs" => php_array!["revision" => -2]])?;
    let previous = read(Some(&context))?;
    print(&format!("Reading previous version of the file: {previous}"));
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), StreamError> {
    run(|line| println!("{line}"))
}
