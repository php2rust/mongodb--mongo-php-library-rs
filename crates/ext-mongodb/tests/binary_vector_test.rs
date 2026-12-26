//! Vectors in `Binary`: `tests/data/binary_vector.tsv` has what
//! `oracle/recorders/binary_vector.php` saw with PHP.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, object};
use php2rs_ext_mongodb::bson::{Binary, Document, VectorType};

/// `json_encode($vector)`: a list of integers or floats.
fn encoded(vector: &PhpArray) -> String {
    let elements: Vec<String> = vector
        .values()
        .map(|value| match value {
            Value::Int(int) => int.to_string(),
            Value::Float(float) => format!("{float:?}"),
            other => panic!("{other:?} is not a number"),
        })
        .collect();
    format!("[{}]", elements.join(","))
}

/// `json_decode($json, true)`.
fn decoded(json: &str) -> PhpArray {
    let document = Document::from_json(format!("{{\"vector\":{json}}}").as_bytes()).unwrap();
    let vector = document.get("vector").unwrap();
    object::to_array(&vector.as_object().map_or_else(
        || vector.clone(),
        |bson| bson.call_method("toPHP", &[]).unwrap().unwrap(),
    ))
}

fn hexadecimal(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap())
        .collect()
}

/// The result as the recorder writes it.
fn shown(result: Result<Binary, Thrown>) -> String {
    match result {
        Ok(binary) => {
            let data: String = binary
                .data()
                .as_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .concat();
            format!(
                "={data} {} {}",
                binary.vector_type().unwrap().name(),
                encoded(&binary.to_array().unwrap())
            )
        }
        Err(error) => format!("!{}: {}", error.class, error.message.to_string_lossy()),
    }
}

#[test]
fn vectors_are_those_of_php() {
    let mut failed = Vec::new();
    for line in include_str!("data/binary_vector.tsv").lines() {
        let [vector_type, data, expected] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{line}");
        };
        let vector_type = match vector_type {
            "Float32" => Some(VectorType::Float32),
            "Int8" => Some(VectorType::Int8),
            "PackedBit" => Some(VectorType::PackedBit),
            _ => None,
        };
        let actual = shown(vector_type.map_or_else(
            || Binary::new(hexadecimal(data), 9),
            |vector_type| Binary::from_vector(&decoded(data), vector_type),
        ));
        if actual != expected {
            failed.push(format!("{line}\n  {actual}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn only_a_vector_has_a_vector_type() {
    let binary = Binary::new("x", 0).unwrap();
    let error = binary.to_array().unwrap_err();
    assert_eq!("MongoDB\\Driver\\Exception\\LogicException", error.class);
    assert_eq!(
        "Expected Binary of type vector (9) but it is 0",
        error.message.to_string_lossy()
    );
    assert_eq!(Err(error), binary.vector_type());
}
