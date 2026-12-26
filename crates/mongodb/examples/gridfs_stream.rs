//! `GridFS` files as streams.
//!
//! After `examples/gridfs_stream.php` of mongodb/mongodb.
//!
//! Upstream: none

use std::env;

use php2rs_compatibility_tools::value::stream::{fclose, feof, fread, fwrite};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, ops, php_array};
use php2rs_mongodb_mongodb::Client;

/// Runs the example. `print` gets each line of the output.
pub fn run(print: fn(&str)) -> Result<(), Thrown> {
    let none = PhpArray::new();
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://127.0.0.1/".to_owned());
    let client = Client::new(Some(&uri), &none, &none)?;
    // The MD5 value is deprecated: without it, uploads are faster.
    let bucket = client
        .get_database("test", &none)?
        .get_grid_fs_bucket(&php_array!["disableMD5" => true])?;

    let stream = bucket.open_upload_stream("hello.txt", &none)?;
    for i in 0..1_000_000 {
        fwrite(&stream, format!("Hello line {i}\n").as_bytes())?;
    }
    // Sends the last data to the server.
    fclose(&stream)?;

    let stream = bucket.open_download_stream_by_name("hello.txt", &none)?;
    let mut size = 0;
    while !feof(&stream)? {
        size += fread(&stream, 1024)?.map_or(0, |data| data.len());
    }
    print(&format!("Read a total of {size} bytes"));

    let id = bucket.file_id_for_stream(&Value::Resource(stream))?;
    bucket.delete(&id)?;
    print(&format!("Deleted file with ID: {}", ops::to_string(&id)?));
    Ok(())
}

#[expect(clippy::print_stdout, reason = "the example shows its output")]
fn main() -> Result<(), Thrown> {
    run(|line| println!("{line}"))
}
