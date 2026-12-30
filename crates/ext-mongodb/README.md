<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-ext-mongodb

The classes of PHP's MongoDB extension (`MongoDB\BSON\*` and
`MongoDB\Driver\*`, ext-mongodb 2.6.0) on the official Rust driver
([`mongodb`](https://crates.io/crates/mongodb)) and its `bson` crate.
`php2rs-mongodb-mongodb` uses it. It is new code: no code of the extension is in it.

[The differences from PHP](https://github.com/php2rust/mongodb--mongo-php-library-rs/blob/main/docs/differences.md) are in the repository.

Unofficial; not affiliated with or endorsed by MongoDB, Inc. Apache License 2.0,
as upstream: see [LICENSE](LICENSE) and [LICENSE-UPSTREAM](LICENSE-UPSTREAM).
