<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-ext-mongodb

The classes of PHP's MongoDB extension (`MongoDB\BSON\*` and
`MongoDB\Driver\*`, ext-mongodb 2.6.0) in Rust, on the official Rust driver
([`mongodb`](https://crates.io/crates/mongodb)) and its `bson` crate.
Unofficial. It is new code: no code of the extension is in it.
`php2rs-mongodb-mongodb`, the port of the PHP library, uses it.

[Documentation](https://docs.rs/php2rs-ext-mongodb) ·
[Source](https://github.com/php2rust/mongodb--mongo-php-library-rs/tree/main/crates/ext-mongodb) ·
[Original PHP extension](https://github.com/mongodb/mongo-php-driver)

```toml
[dependencies]
php2rs-ext-mongodb = "0.1.0"
php2rs-compatibility-tools = "0.1.0"
```

```rust
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_ext_mongodb::bson::Document;
use php2rs_ext_mongodb::driver::{Manager, Query};

let document = Document::from_json(br#"{"name": "Ada", "born": 1815}"#)?;
assert_eq!(
    document.to_relaxed_extended_json(),
    r#"{ "name" : "Ada", "born" : 1815 }"#
);

// This part needs a server.
let manager = Manager::new(Some("mongodb://127.0.0.1:27017"), &PhpArray::new())?;
let query = Query::new(&Value::Array(PhpArray::new()), &PhpArray::new())?;
let cursor = manager.execute_query("test.people", &query, &PhpArray::new())?;
```

[The differences from PHP](https://github.com/php2rust/mongodb--mongo-php-library-rs/blob/main/docs/differences.md) are in the repository.

Unofficial; not affiliated with or endorsed by MongoDB, Inc. Apache License 2.0,
as upstream: see [LICENSE](LICENSE) and [LICENSE-UPSTREAM](LICENSE-UPSTREAM).
