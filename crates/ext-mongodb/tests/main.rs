//! Tests of php2rs-ext-mongodb: the results of PHP 8.4.27 with
//! ext-mongodb 2.6.0 on the same server. They need `MONGODB_URI`.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test code: a panic is a test failure"
)]

mod binary_vector_test;
mod driver_test;
mod extended_json_test;
mod retry_test;
