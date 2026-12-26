//! Extended JSON into BSON as libbson reads it (`Document::fromJSON()` and
//! `PackedArray::fromJSON()`): the canonical, relaxed and legacy forms,
//! with libbson's error messages.
//!
//! Upstream: none

use mongodb::bson::oid::ObjectId;
use mongodb::bson::spec::BinarySubtype;
use mongodb::bson::{self, Bson};
use php2rs_compatibility_tools::value::{Thrown, base64};

use super::json_date::parse_iso8601;
use super::json_number::{double_prefix, hex_prefix, integer};
use crate::exception;

/// The containers that libbson's scanner can hold.
const MAX_LEVELS: usize = 99;

/// The fields of an object in their order.
type Fields = Vec<(String, Bson)>;

/// `Document::fromJSON($json)`.
pub fn document(json: &[u8]) -> Result<bson::Document, Thrown> {
    Ok(Reader::read(json)?.into_iter().collect())
}

/// `PackedArray::fromJSON($json)`: the keys must be 0, 1, 2, ...
pub fn array(json: &[u8]) -> Result<Vec<Bson>, Thrown> {
    let mut items = Vec::new();
    for (index, (key, value)) in Reader::read(json)?.into_iter().enumerate() {
        if key != index.to_string() {
            return Err(error(format!(
                "Received invalid JSON array: expected key {index}, but found \"{key}\""
            )));
        }
        items.push(value);
    }
    Ok(items)
}

fn error(message: impl AsRef<str>) -> Thrown {
    exception::unexpected_value(message.as_ref())
}

fn incomplete() -> Thrown {
    error("Incomplete JSON")
}

fn invalid_input(text: &str, wanted: &str) -> Thrown {
    error(format!(
        "Invalid input string \"{text}\", looking for {wanted}"
    ))
}

/// The type that the first key of an object gives to the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    ObjectId,
    Int32,
    Int64,
    Double,
    Decimal128,
    DateTime,
    Binary,
    Regex,
    Code,
    CodeWithScope,
    Timestamp,
    DbPointer,
    MinKey,
    MaxKey,
    Undefined,
    Symbol,
}

impl Kind {
    fn of(key: &str) -> Option<Self> {
        Some(match key {
            "$oid" => Self::ObjectId,
            "$numberInt" => Self::Int32,
            "$numberLong" => Self::Int64,
            "$numberDouble" => Self::Double,
            "$numberDecimal" => Self::Decimal128,
            "$date" => Self::DateTime,
            "$binary" | "$type" | "$uuid" => Self::Binary,
            "$regularExpression" | "$regex" | "$options" => Self::Regex,
            "$code" => Self::Code,
            "$scope" => Self::CodeWithScope,
            "$timestamp" => Self::Timestamp,
            "$dbPointer" => Self::DbPointer,
            "$minKey" => Self::MinKey,
            "$maxKey" => Self::MaxKey,
            "$undefined" => Self::Undefined,
            "$symbol" => Self::Symbol,
            _ => return None,
        })
    }

    const fn name(self) -> &'static str {
        match self {
            Self::ObjectId => "objectid",
            Self::Int32 => "int32",
            Self::Int64 => "int64",
            Self::Double => "double",
            Self::Decimal128 => "decimal128",
            Self::DateTime => "datetime",
            Self::Binary => "binary",
            Self::Regex => "regex",
            Self::Code => "code",
            Self::CodeWithScope => "code with scope",
            Self::Timestamp => "timestamp",
            Self::DbPointer => "dbpointer",
            Self::MinKey => "minkey",
            Self::MaxKey => "maxkey",
            Self::Undefined => "undefined",
            Self::Symbol => "symbol",
        }
    }

    /// The type that an object with this key looks for.
    const fn family(self) -> Self {
        match self {
            Self::CodeWithScope => Self::Code,
            kind => kind,
        }
    }

    fn invalid_key(self, key: &str) -> Thrown {
        error(format!(
            "Invalid key \"{key}\".  Looking for values for type \"{}\"",
            self.name()
        ))
    }
}

/// The start of a value: a container is open after it, a scalar is read.
#[derive(Debug, Clone)]
enum Token {
    String(String),
    Integer(i64),
    Double(f64),
    Boolean(bool),
    Null,
    Object,
    Array,
}

/// The parts of a typed value, from its keys.
#[derive(Debug, Default)]
struct Parts {
    value: Option<Bson>,
    bytes: Option<Vec<u8>>,
    subtype: Option<u8>,
    pattern: Option<String>,
    options: Option<String>,
    code: Option<String>,
    scope: Option<bson::Document>,
}

struct Reader<'a> {
    json: &'a [u8],
    position: usize,
    depth: usize,
}

impl<'a> Reader<'a> {
    fn read(json: &'a [u8]) -> Result<Fields, Thrown> {
        if json.is_empty() {
            return Err(error("Empty JSON string"));
        }
        let mut reader = Self {
            json,
            position: 0,
            depth: 0,
        };
        let fields = match reader.peek()? {
            b'"' => return Err(reader.syntax("STRING_OUTSIDE_CONTAINER")),
            b'}' | b']' => return Err(reader.syntax("BRACKET_MISMATCH")),
            b',' | b':' => return Err(reader.syntax("STRAY_TOKEN")),
            _ => match reader.token()? {
                Token::Object => reader.fields()?,
                Token::Array => reader
                    .items()?
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| (index.to_string(), value))
                    .collect(),
                scalar => {
                    reader.peek()?;
                    let name = match scalar {
                        Token::Integer(_) => "integer",
                        Token::Double(_) => "double",
                        Token::Boolean(_) => "boolean",
                        _ => "null",
                    };
                    return Err(error(format!(
                        "Invalid read of {name} without key in state REGULAR"
                    )));
                }
            },
        };
        reader.end()?;
        Ok(fields)
    }

    /// What follows the document: libbson stops at the start of another
    /// one, and refuses other tokens.
    fn end(&mut self) -> Result<(), Thrown> {
        match self.next_token_byte() {
            None | Some(b',' | b'{') => Ok(()),
            Some(b'"') => Err(self.syntax("STRING_OUTSIDE_CONTAINER")),
            Some(b':') => Err(self.syntax("STRAY_TOKEN")),
            Some(b'}' | b']') => Err(self.syntax("BRACKET_MISMATCH")),
            Some(byte) => Err(self.misplaced(byte, "CANT_INSERT")),
        }
    }

    fn next_token_byte(&mut self) -> Option<u8> {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.byte() {
            self.position += 1;
        }
        self.byte()
    }

    fn byte(&self) -> Option<u8> {
        self.json.get(self.position).copied()
    }

    /// The next byte that is not white space.
    fn peek(&mut self) -> Result<u8, Thrown> {
        self.next_token_byte().ok_or_else(incomplete)
    }

    /// An error of the scanner at the current byte.
    fn syntax(&self, code: &str) -> Thrown {
        let shown: &[u8] = match &self.byte() {
            // The message is a C string.
            Some(0) | None => return error("Got parse error at \""),
            Some(byte) => &[*byte],
        };
        let mut message = b"Got parse error at \"".to_vec();
        message.extend(shown);
        message.extend(format!("\", position {}: \"{code}\"", self.position).as_bytes());
        exception::unexpected_value(message)
    }

    /// An error for a token that cannot be here.
    fn misplaced(&self, byte: u8, code: &str) -> Thrown {
        match byte {
            b'-' | b'0'..=b'9' | b't' | b'f' | b'n' | b'[' | b'{' => self.syntax(code),
            _ => self.syntax("SPECIAL_EXPECTED"),
        }
    }

    /// The next key of the open object; `None` closes it.
    fn key(&mut self, first: bool) -> Result<Option<String>, Thrown> {
        let mut byte = self.peek()?;
        if byte == b'}' {
            self.position += 1;
            self.depth -= 1;
            return Ok(None);
        }
        if byte == b']' {
            return Err(self.syntax("BRACKET_MISMATCH"));
        }
        if !first {
            match byte {
                b',' => {
                    self.position += 1;
                    byte = self.peek()?;
                    if byte == b'}' || byte == b']' {
                        return Err(self.syntax("TRAILING_COMMA"));
                    }
                }
                b'"' => return Err(self.syntax("STRAY_TOKEN")),
                b'{' => return Err(incomplete()),
                b'[' => return Err(self.syntax("CANT_INSERT")),
                _ => {}
            }
        }
        match byte {
            b'"' => {}
            b',' | b':' => return Err(self.syntax("STRAY_TOKEN")),
            byte => return Err(self.misplaced(byte, "HKEY_EXPECTED")),
        }
        let key = self.string()?;
        if key.contains('\0') {
            return Err(error("invalid bytes in UTF8 string"));
        }
        Ok(Some(key))
    }

    /// The `:` after a key, and the start of the value.
    fn value_start(&mut self) -> Result<Token, Thrown> {
        match self.peek()? {
            b':' => self.position += 1,
            b'}' => return Err(self.syntax("VALUE_EXPECTED")),
            b']' => return Err(self.syntax("BRACKET_MISMATCH")),
            b',' => return Err(self.syntax("STRAY_TOKEN")),
            b'"' => return Err(self.syntax("MISSING_TOKEN")),
            b'{' => return Err(incomplete()),
            byte => return Err(self.misplaced(byte, "CANT_INSERT")),
        }
        match self.peek()? {
            b'}' => Err(self.syntax("VALUE_EXPECTED")),
            b']' => Err(self.syntax("BRACKET_MISMATCH")),
            _ => self.token(),
        }
    }

    fn token(&mut self) -> Result<Token, Thrown> {
        let byte = self.peek()?;
        if self.depth >= MAX_LEVELS && matches!(byte, b'"' | b'{' | b'[' | b'-' | b'0'..=b'9') {
            return Err(self.syntax("LEVELS_EXCEEDED"));
        }
        match byte {
            b'"' => self.string().map(Token::String),
            b'{' | b'[' => {
                self.position += 1;
                self.depth += 1;
                Ok(if byte == b'{' {
                    Token::Object
                } else {
                    Token::Array
                })
            }
            b'-' | b'0'..=b'9' => self.number(),
            b't' => self.word("true", Token::Boolean(true)),
            b'f' => self.word("false", Token::Boolean(false)),
            b'n' => self.word("null", Token::Null),
            b',' | b':' => Err(self.syntax("STRAY_TOKEN")),
            _ => Err(self.syntax("SPECIAL_EXPECTED")),
        }
    }

    /// `true`, `false` or `null`.
    fn word(&mut self, word: &str, token: Token) -> Result<Token, Thrown> {
        for expected in word.bytes() {
            match self.byte() {
                None => return Err(incomplete()),
                Some(byte) if byte == expected => self.position += 1,
                Some(byte) if byte.is_ascii_alphanumeric() => {
                    return Err(self.syntax("SPECIAL_EXPECTED"));
                }
                Some(_) => return Err(self.syntax("SPECIAL_INCOMPLETE")),
            }
        }
        match self.byte() {
            None => Err(incomplete()),
            Some(byte) if is_delimiter(byte) => Ok(token),
            Some(_) => Err(self.syntax("SPECIAL_EXPECTED")),
        }
    }

    /// One or more digits.
    fn digits(&mut self) -> Result<(), Thrown> {
        match self.byte() {
            None => return Err(incomplete()),
            Some(b'0'..=b'9') => {}
            Some(_) => return Err(self.syntax("INVALID_NUMBER")),
        }
        while let Some(b'0'..=b'9') = self.byte() {
            self.position += 1;
        }
        Ok(())
    }

    fn number(&mut self) -> Result<Token, Thrown> {
        let start = self.position;
        let negative = self.byte() == Some(b'-');
        if negative {
            self.position += 1;
        }
        let leading_zero = self.byte() == Some(b'0');
        if leading_zero && !negative {
            self.position += 1;
        } else {
            self.digits()?;
        }
        let mut double = false;
        if self.byte() == Some(b'.') {
            double = true;
            self.position += 1;
            self.digits()?;
        }
        if let Some(b'e' | b'E') = self.byte() {
            double = true;
            self.position += 1;
            if let Some(b'+' | b'-') = self.byte() {
                self.position += 1;
            }
            self.digits()?;
        }
        match self.byte() {
            None => return Err(incomplete()),
            Some(byte) if is_delimiter(byte) => {}
            Some(_) => return Err(self.syntax("INVALID_NUMBER")),
        }
        let text = String::from_utf8_lossy(self.json.get(start..self.position).unwrap_or_default())
            .into_owned();
        if double {
            double_prefix(&text).map(Token::Double)
        } else if leading_zero {
            // The scanner reads a negative number with a leading zero as 0.
            Ok(Token::Integer(0))
        } else {
            scanned_integer(&text, negative).map(Token::Integer)
        }
    }

    /// The string at the current quote.
    fn string(&mut self) -> Result<String, Thrown> {
        let start = self.position;
        if self.depth >= MAX_LEVELS {
            return Err(self.syntax("LEVELS_EXCEEDED"));
        }
        self.position += 1;
        loop {
            match self.byte().ok_or_else(incomplete)? {
                b'"' => break,
                b'\\' => {
                    self.position += 1;
                    match self.byte().ok_or_else(incomplete)? {
                        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' | b'u' => {
                            self.position += 1;
                        }
                        _ => return Err(self.syntax("ESCAPE_INVALID")),
                    }
                }
                0..=0x1f => return Err(self.syntax("WEIRD_WHITESPACE")),
                _ => self.position += 1,
            }
        }
        let raw = self.json.get(start + 1..self.position).unwrap_or_default();
        self.position += 1;
        let text = unescape(raw)
            .map_err(|code| error(format!("error near position {start}: \"{code}\"")))?;
        String::from_utf8(text).map_err(|_| error("invalid bytes in UTF8 string"))
    }

    /// The rest of an open array.
    fn items(&mut self) -> Result<Vec<Bson>, Thrown> {
        let mut items = Vec::new();
        loop {
            match self.peek()? {
                b']' => break,
                b'}' => return Err(self.syntax("BRACKET_MISMATCH")),
                b',' if !items.is_empty() => {
                    self.position += 1;
                    if let b']' | b'}' = self.peek()? {
                        return Err(self.syntax("TRAILING_COMMA"));
                    }
                }
                // The scanner does not miss the comma before a string.
                b'"' => {}
                b'{' if !items.is_empty() => return Err(incomplete()),
                b',' | b':' => return Err(self.syntax("STRAY_TOKEN")),
                byte if !items.is_empty() => return Err(self.misplaced(byte, "CANT_INSERT")),
                _ => {}
            }
            let token = self.token()?;
            items.push(self.value(token)?);
        }
        self.position += 1;
        self.depth -= 1;
        Ok(items)
    }

    /// The rest of an open object without a type.
    fn fields(&mut self) -> Result<Fields, Thrown> {
        let mut fields = Fields::new();
        while let Some(key) = self.key(fields.is_empty())? {
            let token = self.value_start()?;
            fields.push((key, self.value(token)?));
        }
        Ok(fields)
    }

    /// The rest of an object that starts with a field.
    fn fields_after(&mut self, key: String, value: Bson) -> Result<Bson, Thrown> {
        let mut fields = bson::Document::new();
        fields.insert(key, value);
        while let Some(key) = self.key(false)? {
            let token = self.value_start()?;
            fields.insert(key, self.value(token)?);
        }
        Ok(Bson::Document(fields))
    }

    fn value(&mut self, token: Token) -> Result<Bson, Thrown> {
        Ok(match token {
            Token::String(text) => Bson::String(text),
            Token::Integer(number) => {
                i32::try_from(number).map_or(Bson::Int64(number), Bson::Int32)
            }
            Token::Double(number) => Bson::Double(number),
            Token::Boolean(boolean) => Bson::Boolean(boolean),
            Token::Null => Bson::Null,
            Token::Array => Bson::Array(self.items()?),
            Token::Object => {
                let Some(key) = self.key(true)? else {
                    return Ok(Bson::Document(bson::Document::new()));
                };
                if let Some(kind) = Kind::of(&key) {
                    return self.typed(kind.family(), key);
                }
                let token = self.value_start()?;
                let value = self.value(token)?;
                return self.fields_after(key, value);
            }
        })
    }

    /// The rest of an object whose first key gives its type.
    fn typed(&mut self, kind: Kind, first: String) -> Result<Bson, Thrown> {
        let mut parts = Parts::default();
        let mut key = first;
        loop {
            if key == "$type" && parts.bytes.is_none() && parts.subtype.is_none() {
                // `$type` can also be the query operator.
                let token = self.value_start()?;
                let value = match token {
                    Token::Object => self.value(token)?,
                    Token::String(text) => match hex_prefix(&text) {
                        Some(subtype) => {
                            parts.subtype = Some(subtype);
                            match self.next_key(kind)? {
                                Some(next) => {
                                    key = next;
                                    continue;
                                }
                                None => return finish(kind, parts),
                            }
                        }
                        None => Bson::String(text),
                    },
                    token => return Err(unexpected_in_type(kind, &key, &token)),
                };
                return self.fields_after(key, value);
            }
            self.part(kind, &key, &mut parts)?;
            match self.next_key(kind)? {
                Some(next) => key = next,
                None => return finish(kind, parts),
            }
        }
    }

    /// The next key of an object of a type.
    fn next_key(&mut self, kind: Kind) -> Result<Option<String>, Thrown> {
        let Some(key) = self.key(false)? else {
            return Ok(None);
        };
        match Kind::of(&key) {
            Some(other) if other.family() == kind => Ok(Some(key)),
            Some(other) => Err(error(format!(
                "Invalid key \"{key}\".  Looking for values for type \"{}\", got \"{}\"",
                kind.name(),
                other.name()
            ))),
            None => Err(kind.invalid_key(&key)),
        }
    }

    /// The value of a key of a typed object.
    fn part(&mut self, kind: Kind, key: &str, parts: &mut Parts) -> Result<(), Thrown> {
        let token = self.value_start()?;
        match (key, token) {
            ("$binary", Token::Object) => {
                self.binary(parts)?;
                self.closed("IN_BSON_TYPE_BINARY_ENDMAP")
            }
            ("$date", Token::Object) => {
                parts.value = Some(self.date()?);
                self.closed("IN_BSON_TYPE_DATE_ENDMAP")
            }
            ("$regularExpression", Token::Object) => {
                self.regular_expression(parts)?;
                self.closed("IN_BSON_TYPE_REGEX_ENDMAP")
            }
            ("$timestamp", Token::Object) => {
                parts.value = Some(self.timestamp()?);
                self.closed("IN_BSON_TYPE_TIMESTAMP_ENDMAP")
            }
            ("$dbPointer", Token::Object) => self.db_pointers(parts),
            ("$scope", Token::Object) => {
                parts.scope = Some(self.fields()?.into_iter().collect());
                Ok(())
            }
            ("$regularExpression", token) => Err(unexpected("IN_BSON_TYPE_REGEX_STARTMAP", &token)),
            ("$timestamp", token) => Err(unexpected("IN_BSON_TYPE_TIMESTAMP_STARTMAP", &token)),
            ("$dbPointer", token) => Err(unexpected("IN_BSON_TYPE_DBPOINTER_STARTMAP", &token)),
            ("$scope", token) => Err(unexpected("IN_BSON_TYPE_SCOPE_STARTMAP", &token)),
            (key, token) => scalar_part(kind, key, token, parts),
        }
    }

    /// Only the end of the object can follow a type's map; another key
    /// gives an error for its value.
    fn closed(&mut self, state: &str) -> Result<(), Thrown> {
        let mark = (self.position, self.depth);
        if self.key(false)?.is_some() {
            let token = self.value_start()?;
            return Err(unexpected(state, &token));
        }
        (self.position, self.depth) = mark;
        Ok(())
    }

    /// `{"base64": ..., "subType": ...}`.
    fn binary(&mut self, parts: &mut Parts) -> Result<(), Thrown> {
        let mut first = true;
        while let Some(key) = self.key(first)? {
            first = false;
            if key != "base64" && key != "subType" {
                return Err(Kind::Binary.invalid_key(&key));
            }
            match self.value_start()? {
                Token::String(text) if key == "base64" => parts.bytes = Some(decode_base64(&text)?),
                Token::String(text) => {
                    parts.subtype = Some(
                        hex_prefix(&text).ok_or_else(|| invalid_input(&text, "binary subtype"))?,
                    );
                }
                token => return Err(unexpected("IN_BSON_TYPE_BINARY_VALUES", &token)),
            }
        }
        let (missing, present) = match (&parts.bytes, parts.subtype) {
            (Some(_), Some(_)) => return Ok(()),
            (Some(_), None) => ("subType", "base64"),
            (None, _) => ("base64", "subType"),
        };
        Err(error(format!(
            "Missing \"{missing}\" after \"{present}\" reading type \"binary\""
        )))
    }

    /// `{"$numberLong": "..."}`.
    fn date(&mut self) -> Result<Bson, Thrown> {
        let mut milliseconds = 0;
        let mut first = true;
        while let Some(key) = self.key(first)? {
            first = false;
            if key != "$numberLong" {
                return Err(Kind::DateTime.invalid_key(&key));
            }
            match self.value_start()? {
                Token::String(text) => milliseconds = integer(&text)?,
                token => return Err(unexpected("IN_BSON_TYPE_DATE_NUMBERLONG", &token)),
            }
        }
        Ok(date_time(milliseconds))
    }

    /// `{"pattern": ..., "options": ...}`.
    fn regular_expression(&mut self, parts: &mut Parts) -> Result<(), Thrown> {
        let mut first = true;
        while let Some(key) = self.key(first)? {
            first = false;
            if key != "pattern" && key != "options" {
                return Err(Kind::Regex.invalid_key(&key));
            }
            match self.value_start()? {
                Token::String(text) if key == "pattern" => parts.pattern = Some(text),
                Token::String(text) => parts.options = Some(text),
                token => return Err(unexpected("IN_BSON_TYPE_REGEX_VALUES", &token)),
            }
        }
        match (&parts.pattern, &parts.options) {
            (Some(_), Some(_)) => Ok(()),
            (Some(_), None) => Err(error(
                "Missing \"options\" after \"pattern\" in regular expression",
            )),
            (None, _) => Err(error(
                "Missing \"pattern\" after \"options\" in regular expression",
            )),
        }
    }

    /// `{"t": ..., "i": ...}`.
    fn timestamp(&mut self) -> Result<Bson, Thrown> {
        let (mut time, mut increment) = (None, None);
        let mut first = true;
        while let Some(key) = self.key(first)? {
            first = false;
            if key != "t" && key != "i" {
                return Err(Kind::Timestamp.invalid_key(&key));
            }
            let number = match self.value_start()? {
                Token::Integer(number) if number < 0 => {
                    return Err(error(format!("Invalid timestamp value: \"{number}\"")));
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "libbson casts to uint32_t"
                )]
                Token::Integer(number) => number as u32,
                Token::String(text) => {
                    let wanted = if key == "t" {
                        "TIMESTAMP_T"
                    } else {
                        "TIMESTAMP_I"
                    };
                    return Err(invalid_input(&text, wanted));
                }
                token => return Err(unexpected("IN_BSON_TYPE_TIMESTAMP_VALUES", &token)),
            };
            if key == "t" {
                time = Some(number);
            } else {
                increment = Some(number);
            }
        }
        let missing = |field| {
            error(format!(
                "Missing {field} after $timestamp in BSON_TYPE_TIMESTAMP"
            ))
        };
        Ok(Bson::Timestamp(bson::Timestamp {
            time: time.ok_or_else(|| missing("t"))?,
            increment: increment.ok_or_else(|| missing("i"))?,
        }))
    }

    /// `{"$ref": ..., "$id": ...}`, again for each later key.
    fn db_pointers(&mut self, parts: &mut Parts) -> Result<(), Thrown> {
        loop {
            let fields = self.fields()?;
            let mark = (self.position, self.depth);
            if self.key(false)?.is_none() {
                (self.position, self.depth) = mark;
                parts.value = Some(db_pointer(fields)?);
                return Ok(());
            }
            match self.value_start()? {
                Token::Object => {}
                token => return Err(unexpected("IN_BSON_TYPE_DBPOINTER_STARTMAP", &token)),
            }
        }
    }
}

fn db_pointer(fields: Fields) -> Result<Bson, Thrown> {
    if fields.is_empty() {
        return Err(error("Empty $dbPointer"));
    }
    let (mut namespace, mut id) = (None, None);
    for (key, value) in fields {
        match (key.as_str(), value) {
            ("$ref", Bson::String(text)) => namespace = Some(text),
            ("$ref", _) => {
                return Err(error(
                    "$dbPointer.$ref must be a string like \"db.collection\"",
                ));
            }
            ("$id", Bson::ObjectId(oid)) => id = Some(oid),
            ("$id", _) => {
                return Err(error("$dbPointer.$id must be like {\"$oid\": ...\"}"));
            }
            _ => {
                return Err(error(format!("$dbPointer contains invalid key: \"{key}\"")));
            }
        }
    }
    match (namespace, id) {
        (Some(namespace), Some(id)) => pointer(&namespace, id),
        _ => Err(error("$dbPointer requires both $id and $ref")),
    }
}

/// An integer as the scanner counts it: modulo 2 to the power of 64.
fn scanned_integer(text: &str, negative: bool) -> Result<i64, Thrown> {
    let absolute = text
        .bytes()
        .filter(u8::is_ascii_digit)
        .fold(0_u64, |value, digit| {
            value.wrapping_mul(10).wrapping_add(u64::from(digit - b'0'))
        });
    let value = if negative {
        0_i64.checked_sub_unsigned(absolute)
    } else {
        i64::try_from(absolute).ok()
    };
    value.ok_or_else(|| {
        let sign = if negative { "-" } else { "" };
        error(format!("Number \"{sign}{absolute}\" is out of range"))
    })
}

const fn is_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b' ' | b'\t' | b'\n' | b'\r' | b',' | b':' | b'"' | b'{' | b'}' | b'[' | b']'
    )
}

/// A value of a wrong type where the reader waits for a certain value.
fn unexpected(state: &str, token: &Token) -> Thrown {
    error(match token {
        Token::String(text)
            if matches!(
                state,
                "IN_BSON_TYPE_DBPOINTER_STARTMAP" | "IN_BSON_TYPE_SCOPE_STARTMAP"
            ) =>
        {
            format!("Invalid read of \"{text}\" in state \"{state}\"")
        }
        Token::String(_) => format!("Invalid state to look for string: {state}"),
        Token::Integer(number) => format!("Unexpected integer {number} in state \"{state}\""),
        Token::Double(_) => format!("Invalid read of double in state {state}"),
        Token::Boolean(_) => format!("Invalid read of boolean in state {state}"),
        Token::Null => format!("Invalid read of null in state {state}"),
        Token::Object => "Invalid state \"DONE\"".to_owned(),
        Token::Array => format!("Invalid read of \"[\" in state \"{state}\""),
    })
}

/// A value of a wrong type for a key like `$oid`.
fn unexpected_in_type(kind: Kind, key: &str, token: &Token) -> Thrown {
    match token {
        Token::Integer(_) if matches!(kind, Kind::Int32 | Kind::Int64) => error(format!(
            "Invalid state for integer read: {}, expected number as quoted string like \"123\"",
            kind.name().to_uppercase()
        )),
        Token::Integer(number) => error(format!(
            "Unexpected integer {number} in type \"{}\"",
            kind.name()
        )),
        Token::String(text) => invalid_input(text, &kind.name().to_uppercase()),
        Token::Object => error(format!("Unexpected nested object value for \"{key}\" key")),
        token => unexpected("IN_BSON_TYPE", token),
    }
}

const fn date_time(milliseconds: i64) -> Bson {
    Bson::DateTime(bson::DateTime::from_millis(milliseconds))
}

fn decode_base64(text: &str) -> Result<Vec<u8>, Thrown> {
    let bytes = base64::decode(text.as_bytes());
    if base64::encode(&bytes) == text {
        return Ok(bytes);
    }
    Err(invalid_input(text, "base64-encoded binary"))
}

/// The value of a key that is not a map.
fn scalar_part(kind: Kind, key: &str, token: Token, parts: &mut Parts) -> Result<(), Thrown> {
    let value = match (key, token) {
        ("$binary", Token::String(text)) => {
            parts.bytes = Some(decode_base64(&text)?);
            return Ok(());
        }
        ("$type", Token::String(text)) => {
            let subtype =
                hex_prefix(&text).ok_or_else(|| invalid_input(&text, "binary subtype"))?;
            parts.subtype = Some(subtype);
            return Ok(());
        }
        ("$uuid", Token::String(text)) => {
            parts.bytes = Some(
                uuid(&text).ok_or_else(|| invalid_input(&text, "a dash-separated UUID string"))?,
            );
            parts.subtype = Some(4);
            return Ok(());
        }
        ("$regex", Token::String(text)) => {
            parts.pattern = Some(text);
            return Ok(());
        }
        ("$options", Token::String(text)) => {
            parts.options = Some(text);
            return Ok(());
        }
        ("$code", Token::String(text)) => {
            // libbson reads the code as a C string.
            parts.code = Some(text.split('\0').next().unwrap_or_default().to_owned());
            return Ok(());
        }
        ("$oid", Token::String(text)) => ObjectId::parse_str(&text).map_or_else(
            |_| Err(invalid_input(&text, "OID")),
            |id| Ok(Bson::ObjectId(id)),
        )?,
        ("$numberInt", Token::String(text)) => {
            Bson::Int32(i32::try_from(integer(&text)?).map_err(|_| invalid_input(&text, "INT32"))?)
        }
        ("$numberLong", Token::String(text)) => Bson::Int64(integer(&text)?),
        ("$numberDouble", Token::String(text)) => Bson::Double(double_prefix(&text)?),
        ("$numberDecimal", Token::String(text)) if text != "." && !text.is_empty() => {
            Bson::Decimal128(
                text.replace("-nan", "nan")
                    .parse()
                    .map_err(|_| invalid_input(&text, "DECIMAL128"))?,
            )
        }
        ("$date", Token::String(text)) => date_time(parse_iso8601(&text)?),
        ("$date", Token::Integer(number)) => date_time(number),
        ("$minKey", Token::Integer(1)) => Bson::MinKey,
        ("$maxKey", Token::Integer(1)) => Bson::MaxKey,
        ("$minKey" | "$maxKey", Token::Integer(number)) => {
            return Err(error(format!("Invalid MinKey value: \"{number}\"")));
        }
        ("$undefined", Token::Boolean(_)) => Bson::Undefined,
        ("$symbol", Token::String(text)) => Bson::Symbol(text),
        (key, token) => return Err(unexpected_in_type(kind, key, &token)),
    };
    parts.value = Some(value);
    Ok(())
}

/// The value of a typed object at its end.
fn finish(kind: Kind, parts: Parts) -> Result<Bson, Thrown> {
    match kind {
        Kind::Binary => match (parts.bytes, parts.subtype) {
            (Some(bytes), Some(subtype)) => Ok(Bson::Binary(bson::Binary {
                subtype: BinarySubtype::from(subtype),
                bytes,
            })),
            (Some(_), None) => Err(error(
                "Missing \"$type\" after \"$binary\" reading type \"binary\"",
            )),
            (None, _) => Err(error(
                "Missing \"$binary\" after \"$type\" reading type \"binary\"",
            )),
        },
        Kind::Regex => {
            let pattern = parts
                .pattern
                .ok_or_else(|| error("Missing \"$regex\" after \"$options\""))?;
            let given = parts.options.unwrap_or_default();
            let options: String = "ilmsux".chars().filter(|c| given.contains(*c)).collect();
            match (pattern.try_into(), options.try_into()) {
                (Ok(pattern), Ok(options)) => {
                    Ok(Bson::RegularExpression(bson::Regex { pattern, options }))
                }
                _ => Err(error("invalid bytes in UTF8 string")),
            }
        }
        Kind::Code => {
            let code = parts
                .code
                .ok_or_else(|| error("Missing $code after $scope"))?;
            Ok(match parts.scope {
                None => Bson::JavaScriptCode(code),
                Some(scope) => {
                    Bson::JavaScriptCodeWithScope(bson::JavaScriptCodeWithScope { code, scope })
                }
            })
        }
        _ => parts.value.ok_or_else(incomplete),
    }
}

/// A `DBPointer`: the driver's type has no constructor, so it is read from
/// BSON.
fn pointer(namespace: &str, id: ObjectId) -> Result<Bson, Thrown> {
    let invalid = || error("Invalid $dbPointer");
    let length = |value: usize| i32::try_from(value).map_err(|_| invalid());
    // The length, the element's type and empty key, the namespace with its
    // length and final NUL, the identifier, the final NUL.
    let mut data = length(namespace.len() + 24)?.to_le_bytes().to_vec();
    data.extend([0x0c, 0]);
    data.extend(length(namespace.len() + 1)?.to_le_bytes());
    data.extend(namespace.as_bytes());
    data.push(0);
    data.extend(id.bytes());
    data.push(0);
    bson::Document::from_reader(data.as_slice())
        .ok()
        .and_then(|mut document| document.remove(""))
        .ok_or_else(invalid)
}

/// `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`.
fn uuid(text: &str) -> Option<Vec<u8>> {
    let groups: Vec<&str> = text.split('-').collect();
    if !groups.iter().map(|group| group.len()).eq([8, 4, 4, 4, 12]) {
        return None;
    }
    let digits: Vec<u32> = groups
        .concat()
        .chars()
        .map(|c| c.to_digit(16))
        .collect::<Option<_>>()?;
    digits
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => u8::try_from(high * 16 + low).ok(),
            _ => None,
        })
        .collect()
}

/// A string without its escapes, or the scanner's error code.
fn unescape(raw: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut text = Vec::with_capacity(raw.len());
    let mut rest = raw;
    while let Some((&byte, tail)) = rest.split_first() {
        rest = tail;
        if byte != b'\\' {
            text.push(byte);
            continue;
        }
        let Some((&escape, tail)) = rest.split_first() else {
            break;
        };
        rest = tail;
        match escape {
            b'b' => text.push(8),
            b'f' => text.push(12),
            b'n' => text.push(b'\n'),
            b'r' => text.push(b'\r'),
            b't' => text.push(b'\t'),
            b'u' => {
                let mut code = code_unit(&mut rest)?;
                if (0xd800..0xdc00).contains(&code) {
                    if !rest.starts_with(b"\\u") {
                        return Err("INVALID_CODEPOINT");
                    }
                    rest = rest.get(2..).unwrap_or_default();
                    let low = code_unit(&mut rest)?;
                    if !(0xdc00..0xe000).contains(&low) {
                        return Err("INVALID_CODEPOINT");
                    }
                    code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                }
                let c = char::from_u32(code).ok_or("INVALID_CODEPOINT")?;
                text.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
            other => text.push(other),
        }
    }
    Ok(text)
}

/// The four hexadecimal digits of `\uXXXX`.
fn code_unit(rest: &mut &[u8]) -> Result<u32, &'static str> {
    let (digits, tail) = rest.split_first_chunk::<4>().ok_or("UESCAPE_TOOSHORT")?;
    *rest = tail;
    digits.iter().try_fold(0, |code, &digit| {
        char::from(digit)
            .to_digit(16)
            .map(|digit| code * 16 + digit)
            .ok_or("PERCENT_BADHEX")
    })
}
