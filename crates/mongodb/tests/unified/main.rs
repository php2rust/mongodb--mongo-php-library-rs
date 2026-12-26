//! The tests in MongoDB's unified test format, and their runner. They are
//! not in `tests/main.rs`: the fail points of these tests, and
//! `killAllSessions`, disturb each test that uses the server at the same
//! time.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code: PHPUnit's test names, and a panic is a test failure"
)]

mod arguments;
mod context;
mod entity_map;
mod event_observer;
mod expected;
mod is_bson_type;
mod is_bson_type_test;
mod matches;
mod matches_test;
mod operation;
mod requirements;
mod runner;
mod unified_spec_test;
mod unified_test_runner_test;
mod util;
