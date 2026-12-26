//! Extended JSON: `tests/data/extended_json.tsv` has what
//! `oracle/recorders/extended_json.php` saw with PHP.
//!
//! Upstream: none

use std::fmt::Write;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_ext_mongodb::bson::{Document, PackedArray};

fn hexadecimal(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap())
        .collect()
}

/// The result as the recorder writes it.
fn shown(result: Result<Vec<u8>, Thrown>) -> String {
    match result {
        Ok(data) => data.iter().fold("=".to_owned(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        }),
        Err(error) => error
            .message
            .as_bytes()
            .iter()
            .map(|&byte| match byte {
                b' '..=b'~' => char::from(byte).to_string(),
                byte => format!("\\x{byte:02x}"),
            })
            .collect(),
    }
}

/// An array as a document with the keys 0, 1, 2, ...
fn array_data(array: &PackedArray) -> Result<Vec<u8>, Thrown> {
    let value =
        php2rs_compatibility_tools::value::PhpArray::from_iter([("array", array.clone().object())]);
    let data = Document::from_php(&value.into())?.to_bson()?;
    // The length, the type and "array\0" go before; a NUL is after.
    Ok(data[11..data.len() - 1].to_vec())
}

#[test]
fn reads_extended_json_as_libbson() {
    let recorded = include_str!("data/extended_json.tsv");
    let mut failures = Vec::new();
    let mut count = 0;
    for line in recorded.lines() {
        let mut fields = line.split('\t');
        let json = hexadecimal(fields.next().unwrap());
        let document = fields.next().unwrap();
        let array = fields.next().unwrap_or(document);
        for (expected, actual) in [
            (
                document,
                shown(Document::from_json(&json).and_then(|document| document.to_bson())),
            ),
            (
                array,
                shown(PackedArray::from_json(&json).and_then(|array| array_data(&array))),
            ),
        ] {
            count += 1;
            if expected != actual {
                failures.push(format!(
                    "{}\n  PHP:  {expected}\n  Rust: {actual}",
                    String::from_utf8_lossy(&json)
                ));
            }
        }
    }
    assert!(count > 5000, "{count} results");
    assert!(
        failures.is_empty(),
        "{} of {count} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
