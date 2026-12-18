# mongodb--mongo-php-library-rs

<a href="https://www.php2rust.io/"><img src="php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://www.php2rust.io/) · [All projects](https://github.com/php2rust)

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

An unofficial Rust port of [mongodb/mongodb](https://github.com/mongodb/mongo-php-library) 2.6.0, the MongoDB PHP library (`MongoDB\Client`, `Database`, `Collection` and their operations), limited to the parts that [doctrine/mongodb-odm](https://github.com/php2rust/doctrine--mongodb-odm-rs) and zenstruck/foundry use. PHP's ext-mongodb, which the library runs on, is not rewritten: its role is played by the official Rust driver ([`mongodb`](https://crates.io/crates/mongodb)) and [`bson`](https://crates.io/crates/bson) crates. The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| mongodb/mongodb | 1636 | 214 | 1 | 1421 |
| **Total** | 1636 | 214 | 1 | 1421 |

## Differences from upstream

- Operations run on a `Manager` (`execute(&manager)`), which selects the
  server when a command runs; there is no `Server` object.
- `listIndexes()`, `listCollections()`, `listDatabases()` and their
  `*Names()` variants return a `Vec`, not a `CachingIterator`.
- Codecs, the aggregation builder (`builderEncoder`), automatic encryption,
  GridFS, change streams, search indexes and command monitoring are not
  ported: a non-null `codec` or `builderEncoder` option fails its type
  check, and a non-empty `autoEncryption` option throws
  `InvalidArgumentException`.
- PHP's `TypeError` for `array|object` parameters is thrown as a `Thrown`
  of class `TypeError` with PHP's message.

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
start a MongoDB container on a Docker network and point `MONGODB_URI` at it:

```sh
docker network create mongo-test
docker run -d --rm --name mongo-test --network mongo-test mongo:7.0
# run the checks in a container on the same network, with
# MONGODB_URI=mongodb://mongo-test:27017/
docker rm -f mongo-test && docker network rm mongo-test
```

Not affiliated with or endorsed by MongoDB, Inc. See LICENSE and LICENSE-UPSTREAM for copyright and license notices (Apache License 2.0, as upstream).
