# Instructions for agents

This repository is the Rust port of mongodb/mongodb (https://github.com/mongodb/mongo-php-library), pinned in `parity/packages.tsv`. doctrine/mongodb-odm runs on it (php2rust/doctrine--mongodb-odm-rs), and through it zenstruck/foundry's MongoDB support (php2rust/zenstruck--foundry-rs). It ports the complete package; `docs/differences.md` lists the known differences. It holds that one Composer package: match upstream's repository and package boundaries, and organise the code inside the crate the Rust way; every module names the upstream files it ports in its `//! Upstream:` line.

PHP's ext-mongodb (the `MongoDB\BSON` and `MongoDB\Driver` classes the library calls) is a PHP extension, not a Composer package: it is not ported line by line. Its role is played by the official Rust driver (`mongodb`) and `bson` crates; the code that gives their results the ext's PHP shape (classes, type maps, exception classes and messages) names `Upstream: none`. Behaviour is learned from real PHP 8.4.27 with ext-mongodb 2.6.0 against a MongoDB server (`oracle/`, `scripts/record.sh`).

Keep upstream's Apache License 2.0 and MongoDB, Inc.'s copyright notice, avoid unsafe code and publish = false until the owner decides to publish. Run `python scripts/port_check.py` before a merge: `cargo +nightly fmt --check`, clippy `-D warnings`, `cargo test --workspace --all-features`, the script tests and the sources, parity and classes checks (it reuses `dev_check.py full`), and run the Unix-only checks in a fresh Linux container when applicable. Tests that need a server read `MONGODB_URI` and are skipped without it; run them against a `mongo` container with a replica set and `enableTestCommands` before a merge (see README.md).

## Binary files

Never add or commit binary files. No exceptions.

This rule covers all tracked files, including executables, libraries, build
output, archives, databases, raster images, fonts, media, and test fixtures.
Use text SVG source for icons. Generate binary test data from source during
tests and keep the generated files ignored. Do not use Git LFS or encode a
binary file merely to bypass this rule.

The rule applies to repository contents. Local builds and tests may create
ignored binary output; never stage or commit that output.
