//! Upstream: mongodb/mongodb tests/UnifiedSpecTests/UnifiedTestRunnerTest.php

use std::cell::Cell;
use std::path::PathBuf;

use crate::entity_map::EntityMap;
use crate::runner::{TestCase, TestRunner};
use crate::unified_spec_test::server_lock;
use crate::util::uri;

#[test]
fn testEntityMapObserver() {
    let _lock = server_lock();
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/unified/data/entity-map-observer.json");
    let tests = TestCase::from_file(&file).unwrap();
    let Some(uri) = uri() else {
        eprintln!("testEntityMapObserver: skipped, MONGODB_URI is not set");
        return;
    };
    let calls = Cell::new(0);
    let observer = |entities: &EntityMap| {
        for id in ["client0", "database0", "collection0"] {
            assert!(entities.contains(id), "{id}");
        }
        calls.set(calls.get() + 1);
    };
    let mut runner = TestRunner::new(&uri).unwrap();
    runner.entity_map_observer = Some(&observer);
    runner.run(&tests[0]).unwrap();
    assert_eq!(1, calls.get());
}
