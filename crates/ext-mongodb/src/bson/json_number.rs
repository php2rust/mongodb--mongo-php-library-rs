//! Numbers in the strings of extended JSON, read as C reads them.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

use crate::exception;

fn out_of_range(text: &str) -> Thrown {
    exception::unexpected_value(format!("Number \"{text}\" is out of range"))
}

fn trim(text: &str) -> &str {
    text.trim_start_matches([' ', '\t', '\n', '\r', '\u{b}', '\u{c}'])
}

/// C's `strtoll(text, &end, 10)`, where `end` must be the end.
pub fn integer(text: &str) -> Result<i64, Thrown> {
    // C stops at the first NUL.
    let text = text.split('\0').next().unwrap_or_default();
    let number = trim(text);
    let digits = number.strip_prefix(['+', '-']).unwrap_or(number);
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let sign = number.len() - digits.len();
    let read = number.get(..sign + end).unwrap_or_default();
    match read.parse() {
        Ok(value) if end == digits.len() => Ok(value),
        Err(_) if end > 0 => Err(out_of_range(text)),
        _ => Err(exception::unexpected_value(format!(
            "Number \"{text}\" is invalid"
        ))),
    }
}

/// C's `strtod(text, NULL)`: the number that `text` starts with, or 0. The
/// digits of a hexadecimal number stop at the point.
pub fn double_prefix(text: &str) -> Result<f64, Thrown> {
    let number = trim(text);
    let (negative, digits) = match number.as_bytes().first() {
        Some(b'-') => (true, number.get(1..).unwrap_or_default()),
        Some(b'+') => (false, number.get(1..).unwrap_or_default()),
        _ => (false, number),
    };
    let lower = digits.to_ascii_lowercase();
    let value = if lower.starts_with("inf") {
        f64::INFINITY
    } else if lower.starts_with("nan") {
        f64::NAN
    } else if let Some(hexadecimal) = lower.strip_prefix("0x") {
        hexadecimal
            .chars()
            .map_while(|c| c.to_digit(16))
            .fold(0.0, |value, digit| {
                f64::mul_add(value, 16.0, f64::from(digit))
            })
    } else {
        let Some(value) = decimal(&lower) else {
            return Ok(0.0);
        };
        if value.is_infinite() {
            return Err(out_of_range(text));
        }
        value
    };
    Ok(if negative { -value } else { value })
}

/// The decimal number that `text` starts with.
fn decimal(text: &str) -> Option<f64> {
    let digits = |text: &str| {
        text.find(|c: char| !c.is_ascii_digit())
            .unwrap_or(text.len())
    };
    let whole = digits(text);
    let mut end = whole;
    let tail = text.get(whole..).unwrap_or_default();
    if let Some(fraction) = tail.strip_prefix('.') {
        end += 1 + digits(fraction);
    }
    if end == 0 || text.get(..end) == Some(".") {
        return None;
    }
    if let Some(exponent) = text.get(end..).and_then(|tail| tail.strip_prefix('e')) {
        let sign = usize::from(exponent.starts_with(['+', '-']));
        let length = digits(exponent.get(sign..).unwrap_or_default());
        if length > 0 {
            end += 1 + sign + length;
        }
    }
    text.get(..end)?.parse().ok()
}

/// C's `sscanf(text, "%02x", &byte)`: at most two characters, of which a
/// prefix `0x` is a part.
pub fn hex_prefix(text: &str) -> Option<u8> {
    let field: String = trim(text).chars().take(2).collect();
    let end = field
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(field.len());
    field
        .get(..end)
        .and_then(|digits| u8::from_str_radix(digits, 16).ok())
}
