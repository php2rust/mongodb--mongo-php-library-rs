<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-mongodb-mongodb

A port of [mongodb/mongodb](https://github.com/mongodb/mongo-php-library) 2.6.0,
the MongoDB PHP library, to Rust: the client, databases, collections and their
operations, the aggregation builder, codecs, change streams, GridFS and bulk
writes, with the behaviour of the PHP package. It is a component to migrate PHP
applications to Rust. For a new Rust program, use the official driver
([`mongodb`](https://crates.io/crates/mongodb)), which this crate uses too.

## Use

```rust
let none = PhpArray::new();
let client = Client::new(Some("mongodb://127.0.0.1/"), &none, &none)?;
let collection = client.get_collection("test", "users", &none)?;
let document = Value::Array(php_array!["name" => "alcaeus"]);
collection.insert_one(&document, &none)?;
```

[The differences from PHP](https://github.com/php2rust/mongodb--mongo-php-library-rs/blob/main/docs/differences.md) are in the repository.

Unofficial; not affiliated with or endorsed by MongoDB, Inc. Apache License 2.0,
as upstream: see [LICENSE](LICENSE) and [LICENSE-UPSTREAM](LICENSE-UPSTREAM).
