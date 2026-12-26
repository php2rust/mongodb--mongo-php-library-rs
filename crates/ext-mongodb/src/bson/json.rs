//! Extended JSON as libbson writes it (`Document::toCanonicalExtendedJSON()`
//! and `toRelaxedExtendedJSON()`): `{ "key" : value, ... }` with spaces,
//! doubles printed with C's `%.20g`.
//!
//! Upstream: none

use std::fmt::Write;

use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::base64;
use php2rs_compatibility_tools::value::datetime::{DateTimeImmutable, TimeZone};

/// Canonical extended JSON: every number typed.
pub fn to_canonical_extended_json(document: &bson::Document) -> String {
    let mut out = String::new();
    write_document(&mut out, document, Mode::Canonical);
    out
}

/// Relaxed extended JSON: numbers and recent dates bare.
pub fn to_relaxed_extended_json(document: &bson::Document) -> String {
    let mut out = String::new();
    write_document(&mut out, document, Mode::Relaxed);
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Canonical,
    Relaxed,
}

fn write_document(out: &mut String, document: &bson::Document, mode: Mode) {
    if document.is_empty() {
        out.push_str("{ }");
        return;
    }
    out.push_str("{ ");
    for (index, (key, value)) in document.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_string(out, key);
        out.push_str(" : ");
        write_value(out, value, mode);
    }
    out.push_str(" }");
}

fn write_array(out: &mut String, items: &[Bson], mode: Mode) {
    if items.is_empty() {
        out.push_str("[ ]");
        return;
    }
    out.push_str("[ ");
    for (index, value) in items.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        write_value(out, value, mode);
    }
    out.push_str(" ]");
}

/// A JSON string, escaped as libbson escapes it.
fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `{ "$key" : value }` around a raw JSON value.
fn wrap(out: &mut String, key: &str, value: impl FnOnce(&mut String)) {
    out.push_str("{ \"");
    out.push_str(key);
    out.push_str("\" : ");
    value(out);
    out.push_str(" }");
}

fn quoted(out: &mut String, text: &str) {
    write_string(out, text);
}

/// C's `printf("%.20g", value)`.
pub fn format_g20(value: f64) -> String {
    const PRECISION: i32 = 20;
    if value == 0.0 {
        return if value.is_sign_negative() { "-0" } else { "0" }.to_owned();
    }
    let scientific = format!(
        "{:.*e}",
        usize::try_from(PRECISION - 1).unwrap_or(19),
        value
    );
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-4..PRECISION).contains(&exponent) {
        let decimals = usize::try_from(PRECISION - 1 - exponent).unwrap_or(0);
        let fixed = format!("{value:.decimals$}");
        trim_fraction(&fixed).to_owned()
    } else {
        let mantissa = trim_fraction(mantissa);
        let sign = if exponent < 0 { '-' } else { '+' };
        format!("{mantissa}e{sign}{:02}", exponent.abs())
    }
}

fn trim_fraction(text: &str) -> &str {
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        text
    }
}

/// A double as libbson writes it: `%.20g`, with `.0` when that looks like
/// an integer.
fn double_text(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    let mut text = format_g20(value);
    if !text.contains(['.', 'e', 'E']) {
        text.push_str(".0");
    }
    text
}

/// An ISO 8601 date (`2014-11-20T01:03:31.987Z`), as libbson writes a
/// relaxed date between 1970 and 9999.
fn iso_date(milliseconds: i64) -> String {
    let date = DateTimeImmutable::from_timestamp(milliseconds.div_euclid(1000), 0, TimeZone::Utc);
    let millis = milliseconds.rem_euclid(1000);
    let mut text = date.format("Y-m-d\\TH:i:s");
    if millis != 0 {
        let _ = write!(text, ".{millis:03}");
    }
    text.push('Z');
    text
}

fn write_value(out: &mut String, value: &Bson, mode: Mode) {
    match value {
        Bson::Double(f) => {
            let text = double_text(*f);
            if mode == Mode::Relaxed && f.is_finite() {
                out.push_str(&text);
            } else {
                wrap(out, "$numberDouble", |out| quoted(out, &text));
            }
        }
        Bson::String(s) => write_string(out, s),
        Bson::Document(document) => write_document(out, document, mode),
        Bson::Array(items) => write_array(out, items, mode),
        Bson::Binary(binary) => wrap(out, "$binary", |out| {
            out.push_str("{ \"base64\" : ");
            quoted(out, &base64::encode(&binary.bytes));
            out.push_str(", \"subType\" : ");
            quoted(out, &format!("{:02x}", u8::from(binary.subtype)));
            out.push_str(" }");
        }),
        Bson::Undefined => out.push_str("{ \"$undefined\" : true }"),
        Bson::ObjectId(id) => wrap(out, "$oid", |out| quoted(out, &id.to_hex())),
        Bson::Boolean(b) => out.push_str(if *b { "true" } else { "false" }),
        Bson::DateTime(date) => {
            let millis = date.timestamp_millis();
            // 253402300800000 is 10000-01-01T00:00:00Z.
            if mode == Mode::Relaxed && (0..253_402_300_800_000).contains(&millis) {
                wrap(out, "$date", |out| quoted(out, &iso_date(millis)));
            } else {
                wrap(out, "$date", |out| {
                    wrap(out, "$numberLong", |out| quoted(out, &millis.to_string()));
                });
            }
        }
        Bson::Null => out.push_str("null"),
        Bson::RegularExpression(regex) => wrap(out, "$regularExpression", |out| {
            out.push_str("{ \"pattern\" : ");
            quoted(out, regex.pattern.as_str());
            out.push_str(", \"options\" : ");
            quoted(out, regex.options.as_str());
            out.push_str(" }");
        }),
        Bson::DbPointer(_) => out.push_str("{ \"$dbPointer\" : { } }"),
        Bson::JavaScriptCode(code) => wrap(out, "$code", |out| quoted(out, code)),
        Bson::JavaScriptCodeWithScope(code) => {
            out.push_str("{ \"$code\" : ");
            quoted(out, &code.code);
            out.push_str(", \"$scope\" : ");
            write_document(out, &code.scope, mode);
            out.push_str(" }");
        }
        Bson::Symbol(symbol) => wrap(out, "$symbol", |out| quoted(out, symbol)),
        Bson::Int32(i) => {
            if mode == Mode::Relaxed {
                let _ = write!(out, "{i}");
            } else {
                wrap(out, "$numberInt", |out| quoted(out, &i.to_string()));
            }
        }
        Bson::Timestamp(timestamp) => {
            let _ = write!(
                out,
                "{{ \"$timestamp\" : {{ \"t\" : {}, \"i\" : {} }} }}",
                timestamp.time, timestamp.increment
            );
        }
        Bson::Int64(i) => {
            if mode == Mode::Relaxed {
                let _ = write!(out, "{i}");
            } else {
                wrap(out, "$numberLong", |out| quoted(out, &i.to_string()));
            }
        }
        Bson::Decimal128(decimal) => {
            wrap(out, "$numberDecimal", |out| {
                quoted(out, &decimal.to_string());
            });
        }
        Bson::MaxKey => out.push_str("{ \"$maxKey\" : 1 }"),
        Bson::MinKey => out.push_str("{ \"$minKey\" : 1 }"),
    }
}

#[cfg(test)]
mod tests {
    use super::format_g20;

    #[test]
    fn formats_like_printf_g20() {
        assert_eq!("0.10000000000000000555", format_g20(0.1));
        assert_eq!("1", format_g20(1.0));
        assert_eq!("1.5", format_g20(1.5));
        assert_eq!("1e+20", format_g20(1e20));
        assert_eq!(
            "12345678901234567168",
            format_g20(12_345_678_901_234_567_890.0)
        );
        assert_eq!("0.00010000000000000000479", format_g20(0.0001));
        assert_eq!("1.0000000000000000818e-05", format_g20(0.00001));
    }
}
