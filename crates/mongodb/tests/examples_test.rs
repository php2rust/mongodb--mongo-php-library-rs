//! The files in `examples/`, and their output.
//!
//! Upstream: mongodb/mongodb tests/ExamplesTest.php

use std::cell::RefCell;
use std::fmt::Debug;

use crate::support::uri;

/// Declares the examples as modules. Their `main()` is not used here.
macro_rules! examples {
    ($($name:ident $path:literal)*) => {$(
        #[path = $path]
        #[expect(dead_code, reason = "the test runs the example without its main function")]
        mod $name;
    )*};
}

examples! {
    aggregate "../examples/aggregate.rs"
    bulk "../examples/bulk.rs"
    changestream "../examples/changestream.rs"
    command_logger "../examples/command_logger.rs"
    gridfs_stream "../examples/gridfs_stream.rs"
    gridfs_stream_wrapper "../examples/gridfs_stream_wrapper.rs"
    gridfs_upload "../examples/gridfs_upload.rs"
    persistable "../examples/persistable.rs"
    typemap "../examples/typemap.rs"
    with_transaction "../examples/with_transaction.rs"
}

/// The function of an example: its argument prints a line.
type Example<E> = fn(fn(&str)) -> Result<(), E>;

/// The lines that an example prints.
#[track_caller]
fn output<E: Debug>(run: Example<E>) -> Vec<String> {
    thread_local! {
        static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    run(|text| {
        LINES.with_borrow_mut(|lines| lines.extend(text.split('\n').map(str::to_owned)));
    })
    .unwrap();
    LINES.take()
}

/// `assertStringMatchesFormat()`: `%d` is an integer, `%s` is text.
#[track_caller]
fn assert_lines(expected: &[&str], lines: &[String]) {
    assert_eq!(expected.len(), lines.len(), "{lines:#?}");
    for (expected, line) in expected.iter().zip(lines) {
        assert!(matches(expected, line), "{expected}\n{line}");
    }
}

fn matches(format: &str, line: &str) -> bool {
    let Some(start) = format.find('%') else {
        return format == line;
    };
    let Some(line) = line.strip_prefix(&format[..start]) else {
        return false;
    };
    let rest = &format[start + 2..];
    let is_number = format[start..].starts_with("%d");
    line.char_indices().any(|(end, last)| {
        let end = end + last.len_utf8();
        let text = &line[..end];
        (!is_number || text.parse::<i64>().is_ok()) && matches(rest, &line[end..])
    })
}

/// All but `sdam_logger`: this port has no `SDAMSubscriber`. The examples
/// with `GridFS` use the same bucket, one after the other.
#[test]
fn testExamples() {
    if uri().is_none() {
        return;
    }
    let group = "{ \"_id\" : null, \"totalCount\" : 100, \"evenCount\" : %d, \"oddCount\" : %d, \"maxValue\" : %d, \"minValue\" : %d }";
    assert_lines(&[group], &output(aggregate::run));
    assert_lines(&["%s"; 8], &output(bulk::run));
    let command = |name: &str| {
        let lines = [
            format!("{name} command started"),
            "command: %s".to_owned(),
            String::new(),
            format!("{name} command succeeded"),
            "reply: %s".to_owned(),
            String::new(),
        ];
        lines.map(|line| &*line.leak())
    };
    let documents = ["%s"].repeat(2);
    let expected = [
        &command("drop")[..],
        &command("insert"),
        &command("update"),
        &command("find"),
        &documents,
        &command("getMore"),
        &["%s"],
    ];
    assert_lines(&expected.concat(), &output(command_logger::run));
    assert_lines(
        &["Read a total of 17888890 bytes", "Deleted file with ID: %s"],
        &output(gridfs_stream::run),
    );
    assert_lines(
        &[
            "Inserted file with ID: %s",
            "File contents: Hello world!",
            "Deleted file with ID: %s",
        ],
        &output(gridfs_upload::run),
    );
    assert_lines(
        &[
            "File exists: no",
            "Writing file",
            "File exists: yes",
            "Reading file: Hello, GridFS!",
            "Writing new version of the file",
            "Reading new version of the file: Hello, GridFS! (v2)",
            "Reading previous version of the file: Hello, GridFS!",
        ],
        &output(gridfs_stream_wrapper::run),
    );
    assert_lines(
        &[
            r"MongoDB\Examples\Persistable\PersistableEntry %s: alcaeus",
            r"MongoDB\Examples\Persistable\PersistableEmail work: alcaeus@example.com",
            r"MongoDB\Examples\Persistable\PersistableEmail private: secret@example.com",
        ],
        &output(persistable::run),
    );
    assert_lines(
        &[
            r"MongoDB\Examples\Typemap\TypeMapEntry %s: alcaeus",
            r"MongoDB\Examples\Typemap\TypeMapEmail work: alcaeus@example.com",
            r"MongoDB\Examples\Typemap\TypeMapEmail private: secret@example.com",
        ],
        &output(typemap::run),
    );
}

#[test]
fn testChangeStream() {
    if uri().is_none() {
        return;
    }
    let expected = [&["%s"; 10][..], &["Aborting after 3 seconds..."]].concat();
    assert_lines(&expected, &output(changestream::run));
}

#[test]
fn testWithTransaction() {
    if uri().is_none() {
        return;
    }
    assert_lines(&["%s"; 3], &output(with_transaction::run));
}
