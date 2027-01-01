//! Strict integer-only JSON. A float is refused at the field path.
//! Canonical form sorts object keys and writes no insignificant whitespace.

use std::fmt::Write as _;

/// A JSON value that cannot hold a float.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// JSON null.
    Null,
    /// true or false.
    Bool(bool),
    /// An integer. Floats never become this.
    Int(i128),
    /// A string.
    Str(String),
    /// An array.
    Arr(Vec<Json>),
    /// An object, keys in parse order until canonicalized.
    Obj(Vec<(String, Json)>),
}

/// A refusal that names the field path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonError {
    /// Field path, for example `vstrands[0].row`.
    pub field: String,
    /// Why the reader refused.
    pub message: String,
}

impl JsonError {
    fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl Json {
    /// Object field, if this is an object and the key is present.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Object fields, if this is an object.
    pub fn as_obj(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(fields) => Some(fields),
            _ => None,
        }
    }

    /// Array items, if this is an array.
    pub fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }

    /// Integer, if this is an integer.
    pub fn as_int(&self) -> Option<i128> {
        match self {
            Json::Int(v) => Some(*v),
            _ => None,
        }
    }

    /// String, if this is a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(v) => Some(v),
            _ => None,
        }
    }
}

/// Parse one JSON document. Trailing data is refused.
pub fn parse_json(text: &str) -> Result<Json, JsonError> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    let value = p.parse_value("$")?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(JsonError::new("$", "trailing data after JSON value"));
    }
    Ok(value)
}

/// Canonical bytes: sorted keys, no whitespace, integers with no leading zeros.
pub fn canonical_bytes(value: &Json) -> Vec<u8> {
    let mut out = String::new();
    write_canonical(value, &mut out);
    out.into_bytes()
}

fn write_canonical(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Int(v) => {
            let _ = write!(out, "{v}");
        }
        Json::Str(s) => write_string(s, out),
        Json::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        Json::Obj(fields) => {
            let mut keys: Vec<&(String, Json)> = fields.iter().collect();
            keys.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
            out.push('{');
            for (i, (k, v)) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(k, out);
                out.push(':');
                write_canonical(v, out);
            }
            out.push('}');
        }
    }
}

fn utf8_width(lead: u8) -> Option<usize> {
    match lead {
        0xC2..=0xDF => Some(2),
        0xE0..=0xEF => Some(3),
        0xF0..=0xF4 => Some(4),
        _ => None,
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t')
        {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self, path: &str) -> Result<Json, JsonError> {
        self.skip_ws();
        if self.pos >= self.bytes.len() {
            return Err(JsonError::new(path, "unexpected end of input"));
        }
        match self.bytes[self.pos] {
            b'n' => self.lit(path, b"null", Json::Null),
            b't' => self.lit(path, b"true", Json::Bool(true)),
            b'f' => self.lit(path, b"false", Json::Bool(false)),
            b'"' => self.parse_string(path).map(Json::Str),
            b'[' => self.parse_array(path),
            b'{' => self.parse_object(path),
            b'-' | b'0'..=b'9' => self.parse_number(path),
            other => Err(JsonError::new(
                path,
                format!("unexpected byte `{}`", other as char),
            )),
        }
    }

    fn lit(&mut self, path: &str, lit: &[u8], value: Json) -> Result<Json, JsonError> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(value)
        } else {
            Err(JsonError::new(path, "invalid literal"))
        }
    }

    fn parse_array(&mut self, path: &str) -> Result<Json, JsonError> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b']' {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            let child = format!("{path}[{}]", items.len());
            items.push(self.parse_value(&child)?);
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Err(JsonError::new(path, "unterminated array"));
            }
            match self.bytes[self.pos] {
                b',' => {
                    self.pos += 1;
                    self.skip_ws();
                    if self.pos < self.bytes.len() && self.bytes[self.pos] == b']' {
                        return Err(JsonError::new(path, "trailing comma"));
                    }
                }
                b']' => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err(JsonError::new(path, "expected comma or end of array")),
            }
        }
    }

    fn parse_object(&mut self, path: &str) -> Result<Json, JsonError> {
        self.pos += 1;
        let mut fields: Vec<(String, Json)> = Vec::new();
        self.skip_ws();
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b'}' {
            self.pos += 1;
            return Ok(Json::Obj(fields));
        }
        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() || self.bytes[self.pos] != b'"' {
                return Err(JsonError::new(path, "object key must be a string"));
            }
            let key = self.parse_string(path)?;
            let child = if path == "$" {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            if fields.iter().any(|(k, _)| k == &key) {
                return Err(JsonError::new(&child, "duplicate key"));
            }
            self.skip_ws();
            if self.pos >= self.bytes.len() || self.bytes[self.pos] != b':' {
                return Err(JsonError::new(&child, "expected colon"));
            }
            self.pos += 1;
            let value = self.parse_value(&child)?;
            fields.push((key, value));
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Err(JsonError::new(path, "unterminated object"));
            }
            match self.bytes[self.pos] {
                b',' => {
                    self.pos += 1;
                    self.skip_ws();
                    if self.pos < self.bytes.len() && self.bytes[self.pos] == b'}' {
                        return Err(JsonError::new(path, "trailing comma"));
                    }
                }
                b'}' => {
                    self.pos += 1;
                    return Ok(Json::Obj(fields));
                }
                _ => return Err(JsonError::new(path, "expected comma or end of object")),
            }
        }
    }

    fn parse_string(&mut self, path: &str) -> Result<String, JsonError> {
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    if self.pos >= self.bytes.len() {
                        return Err(JsonError::new(path, "unterminated escape"));
                    }
                    let e = self.bytes[self.pos];
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err(JsonError::new(path, "short unicode escape"));
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .map_err(|_| JsonError::new(path, "bad unicode escape"))?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| JsonError::new(path, "bad unicode escape"))?;
                            let ch = char::from_u32(code)
                                .ok_or_else(|| JsonError::new(path, "bad unicode scalar"))?;
                            out.push(ch);
                            self.pos += 4;
                        }
                        _ => return Err(JsonError::new(path, "bad escape")),
                    }
                }
                c if c < 0x20 => {
                    return Err(JsonError::new(path, "raw control character in string"))
                }
                c if c < 0x80 => out.push(c as char),
                c => {
                    let width = utf8_width(c)
                        .ok_or_else(|| JsonError::new(path, "invalid UTF-8 in string"))?;
                    let start = self.pos - 1;
                    for _ in 1..width {
                        if self.pos >= self.bytes.len() {
                            return Err(JsonError::new(path, "truncated UTF-8 in string"));
                        }
                        self.pos += 1;
                    }
                    let chunk = std::str::from_utf8(&self.bytes[start..self.pos])
                        .map_err(|_| JsonError::new(path, "invalid UTF-8 in string"))?;
                    out.push_str(chunk);
                }
            }
        }
        Err(JsonError::new(path, "unterminated string"))
    }

    fn parse_number(&mut self, path: &str) -> Result<Json, JsonError> {
        let start = self.pos;
        if self.bytes[self.pos] == b'-' {
            self.pos += 1;
        }
        if self.pos >= self.bytes.len() || !self.bytes[self.pos].is_ascii_digit() {
            return Err(JsonError::new(path, "invalid number"));
        }
        if self.bytes[self.pos] == b'0' {
            self.pos += 1;
            if self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                return Err(JsonError::new(path, "leading zero"));
            }
        } else {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
        }
        let mut float = false;
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b'.' {
            float = true;
            self.pos += 1;
            if self.pos >= self.bytes.len() || !self.bytes[self.pos].is_ascii_digit() {
                return Err(JsonError::new(path, "float literal refused"));
            }
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
        }
        if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'e' | b'E') {
            float = true;
            self.pos += 1;
            if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'+' | b'-') {
                self.pos += 1;
            }
            if self.pos >= self.bytes.len() || !self.bytes[self.pos].is_ascii_digit() {
                return Err(JsonError::new(path, "float literal refused"));
            }
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
        }
        if float {
            return Err(JsonError::new(path, "float literal refused"));
        }
        let raw = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| JsonError::new(path, "invalid number"))?;
        let value = raw
            .parse::<i128>()
            .map_err(|_| JsonError::new(path, "integer out of range"))?;
        Ok(Json::Int(value))
    }
}
