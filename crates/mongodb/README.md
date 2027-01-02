<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-mongodb-mongodb

An unofficial Rust port of
[mongodb/mongodb](https://github.com/mongodb/mongo-php-library) 2.6.0: the
MongoDB library of PHP, with collections, the aggregation builder, codecs,
change streams and GridFS.

[Documentation](https://docs.rs/php2rs-mongodb-mongodb) ·
[Source](https://github.com/php2rust/mongodb--mongo-php-library-rs/tree/main/crates/mongodb) ·
[Original PHP package](https://github.com/mongodb/mongo-php-library)

```toml
[dependencies]
php2rs-mongodb-mongodb = "0.1.0"
php2rs-compatibility-tools = "0.1.0"
```

```rust
use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_mongodb_mongodb::Client;

let none = PhpArray::new();
let client = Client::new(Some("mongodb://127.0.0.1/"), &none, &none)?;
let users = client.get_collection("test", "users", &none)?;

let ada = Value::Array(php_array!["name" => "Ada", "born" => 1815]);
users.insert_one(&ada, &none)?;
let found = users.find_one(&Value::Array(php_array!["name" => "Ada"]), &none)?;
assert!(!found.is_null());
```

It is a component to migrate PHP applications to Rust. For a new Rust program,
use the official driver ([`mongodb`](https://crates.io/crates/mongodb)), which
this crate uses too.

[The differences from PHP](https://github.com/php2rust/mongodb--mongo-php-library-rs/blob/main/docs/differences.md) are in the repository.

Unofficial; not affiliated with or endorsed by MongoDB, Inc. Apache License 2.0,
as upstream: see [LICENSE](LICENSE) and [LICENSE-UPSTREAM](LICENSE-UPSTREAM).
