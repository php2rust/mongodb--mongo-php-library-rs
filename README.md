<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# mongodb--mongo-php-library-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [mongodb/mongodb](https://github.com/mongodb/mongo-php-library) 2.6.0, the MongoDB PHP library (`MongoDB\Client`, `Database`, `Collection` and their operations): the client, databases, collections and their operations, the aggregation builder, codecs, change streams, GridFS and bulk writes. [doctrine/mongodb-odm](https://github.com/php2rust/doctrine--mongodb-odm-rs) uses it. PHP's ext-mongodb, which the library runs on, is not rewritten: its role is played by the official Rust driver ([`mongodb`](https://crates.io/crates/mongodb)) and [`bson`](https://crates.io/crates/bson) crates, and `crates/ext-mongodb` gives their results the form of PHP. The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| mongodb/mongodb | 1636 | 1540 | 96 | 0 |
| **Total** | 1636 | 1540 | 96 | 0 |

The 96 tests that are `n/a` need libmongocrypt (58), a sharded cluster, MongoDB
Atlas or an old server, or test something that Rust does not permit. Each one has
its reason in `parity/mongodb/mongodb.tsv`.

| Crate | Version | Port of |
|---|---|---|
| `php2rs-mongodb-mongodb` | 0.1.0+2.6.0 | mongodb/mongodb 2.6.0 |
| `php2rs-ext-mongodb` | 0.1.0+2.6.0 | the classes of ext-mongodb 2.6.0 that the library uses |

`old-names/` has the crates with the names from before; they only forward to these.

## Differences from PHP

[docs/differences.md](docs/differences.md) is the list.

## Use

```rust
let none = PhpArray::new();
let client = Client::new(Some("mongodb://127.0.0.1/"), &none, &none)?;
let collection = client.get_collection("test", "users", &none)?;
let document = Value::Array(php_array!["name" => "alcaeus"]);
collection.insert_one(&document, &none)?;
```

`crates/mongodb/examples/` has the examples of upstream.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` with and without `--all-features`,
`cargo test --workspace --all-features`, the script tests and the sources,
parity and classes checks. It reuses `dev_check.py full`. Every check runs
even after a failure; the failures are listed at the end.

The tests that need a server, as upstream's functional tests do, read
`MONGODB_URI` (upstream's variable) and are skipped without it. To run them,
start a MongoDB container and point `MONGODB_URI` at it:

```sh
docker run -d --rm --name mongo-test --network host mongo:7.0 \
  --replSet rs0 --bind_ip 127.0.0.1 --setParameter enableTestCommands=1
docker exec mongo-test mongosh --quiet --eval \
  "rs.initiate({_id: 'rs0', members: [{_id: 0, host: '127.0.0.1:27017'}]})"
export MONGODB_URI='mongodb://127.0.0.1:27017/?replicaSet=rs0'
python scripts/port_check.py
docker rm -f mongo-test
```

The tests need a replica set (transactions, change streams) and
`enableTestCommands` (fail points). `scripts/fetch-upstream.sh` gets MongoDB's
shared test files; without them, the tests in `tests/unified` do nothing.

Not affiliated with or endorsed by MongoDB, Inc. See LICENSE and LICENSE-UPSTREAM for copyright and license notices (Apache License 2.0, as upstream).
