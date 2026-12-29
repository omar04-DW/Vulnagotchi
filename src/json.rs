//! Just enough JSON to talk to the interface and to keep a diary.

use std::fmt::{self, Write};

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

/// `map! { "name": value, ... }`
#[macro_export]
macro_rules! map {
    ($($key:literal : $value:expr),* $(,)?) => { $crate::json::Json::Map(vec![$(($key.to_string(), $crate::json::Json::from($value))),*]) };
}

macro_rules! numbers {
    ($($kind:ty),*) => { $(impl From<$kind> for Json { fn from(value: $kind) -> Self { Json::Number(value as f64) } })* };
}
numbers!(f64, i64, u64, u32, i32, usize);

impl From<bool> for Json {
    fn from(value: bool) -> Self { Json::Bool(value) }
}
impl From<&str> for Json {
    fn from(value: &str) -> Self { Json::Text(value.into()) }
}
impl From<String> for Json {
    fn from(value: String) -> Self { Json::Text(value) }
}
impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(value: Option<T>) -> Self { value.map_or(Json::Null, Into::into) }
}
impl<T: Into<Json>> From<Vec<T>> for Json {
    fn from(value: Vec<T>) -> Self { Json::List(value.into_iter().map(Into::into).collect()) }
}

static NOTHING: Json = Json::Null;

impl Json {
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Map(pairs) => pairs.iter().find(|(name, _)| name == key).map_or(&NOTHING, |(_, value)| value),
            _ => &NOTHING,
        }
    }
    pub fn text(&self) -> &str {
        if let Json::Text(text) = self { text } else { "" }
    }
    pub fn number(&self) -> f64 {
        if let Json::Number(number) = self { *number } else { 0.0 }
    }
    pub fn truth(&self) -> bool {
        matches!(self, Json::Bool(true))
    }
    pub fn list(&self) -> &[Json] {
        if let Json::List(items) = self { items } else { &[] }
    }

    pub fn parse(text: &str) -> Option<Json> {
        let mut reader = Reader { bytes: text.as_bytes(), at: 0, depth: 0 };
        let value = reader.value()?;
        reader.space();
        (reader.at == reader.bytes.len()).then_some(value)
    }
}

impl fmt::Display for Json {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Json::Null => out.write_str("null"),
            Json::Bool(value) => write!(out, "{value}"),
            Json::Number(value) if value.is_finite() => write!(out, "{value}"),
            Json::Number(_) => out.write_str("null"),
            Json::Text(text) => quote(out, text),
            Json::List(items) => {
                out.write_char('[')?;
                for (index, item) in items.iter().enumerate() {
                    if index > 0 { out.write_char(',')?; }
                    write!(out, "{item}")?;
                }
                out.write_char(']')
            }
            Json::Map(pairs) => {
                out.write_char('{')?;
                for (index, (key, value)) in pairs.iter().enumerate() {
                    if index > 0 { out.write_char(',')?; }
                    quote(out, key)?;
                    write!(out, ":{value}")?;
                }
                out.write_char('}')
            }
        }
    }
}

fn quote(out: &mut fmt::Formatter, text: &str) -> fmt::Result {
    out.write_char('"')?;
    for letter in text.chars() {
        match letter {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\n' => out.write_str("\\n")?,
            control if (control as u32) < 0x20 => write!(out, "\\u{:04x}", control as u32)?,
            other => out.write_char(other)?,
        }
    }
    out.write_char('"')
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\n' | b'\r' | b'\t')) { self.at += 1; }
    }
    fn take(&mut self, expected: &[u8]) -> Option<()> {
        self.bytes[self.at..].starts_with(expected).then(|| self.at += expected.len())
    }
    fn next(&mut self) -> Option<u8> {
        self.space();
        self.bytes.get(self.at).copied()
    }

    fn value(&mut self) -> Option<Json> {
        // A hostile text could nest a million lists to exhaust the stack.
        self.depth += 1;
        if self.depth > 64 { return None; }
        let value = match self.next()? {
            b'n' => self.take(b"null").map(|()| Json::Null),
            b't' => self.take(b"true").map(|()| Json::Bool(true)),
            b'f' => self.take(b"false").map(|()| Json::Bool(false)),
            b'"' => self.string().map(Json::Text),
            b'[' => {
                let mut items = vec![];
                self.each(b']', |reader| { items.push(reader.value()?); Some(()) })?;
                Some(Json::List(items))
            }
            b'{' => {
                let mut pairs = vec![];
                self.each(b'}', |reader| {
                    reader.space();
                    let key = reader.string()?;
                    reader.space();
                    reader.take(b":")?;
                    pairs.push((key, reader.value()?));
                    Some(())
                })?;
                Some(Json::Map(pairs))
            }
            _ => {
                let start = self.at;
                while matches!(self.bytes.get(self.at), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) { self.at += 1; }
                std::str::from_utf8(&self.bytes[start..self.at]).ok()?.parse().ok().map(Json::Number)
            }
        };
        self.depth -= 1;
        value
    }

    fn each(&mut self, end: u8, mut read: impl FnMut(&mut Self) -> Option<()>) -> Option<()> {
        self.at += 1;
        if self.next()? == end { self.at += 1; return Some(()); }
        loop {
            read(self)?;
            let mark = self.next()?;
            self.at += 1;
            if mark == end { return Some(()); }
            if mark != b',' { return None; }
        }
    }

    fn string(&mut self) -> Option<String> {
        self.take(b"\"")?;
        let mut text = vec![];
        loop {
            let byte = *self.bytes.get(self.at)?;
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(text).ok(),
                b'\\' => {
                    let escape = *self.bytes.get(self.at)?;
                    self.at += 1;
                    let letter = match escape {
                        b'n' => '\n', b'r' => '\r', b't' => '\t', b'b' => '\u{8}', b'f' => '\u{c}',
                        b'u' => {
                            let mut code = self.hex()?;
                            if (0xD800..0xDC00).contains(&code) {
                                self.take(b"\\u")?;
                                code = 0x10000 + ((code - 0xD800) << 10) + self.hex()?.checked_sub(0xDC00)?;
                            }
                            char::from_u32(code)?
                        }
                        b'"' | b'\\' | b'/' => escape as char,
                        _ => return None,
                    };
                    text.extend_from_slice(letter.encode_utf8(&mut [0; 4]).as_bytes());
                }
                0..=0x1F => return None,
                other => text.push(other),
            }
        }
    }

    fn hex(&mut self) -> Option<u32> {
        let digits = std::str::from_utf8(self.bytes.get(self.at..self.at + 4)?).ok()?;
        self.at += 4;
        u32::from_str_radix(digits, 16).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_can_be_read() {
        let value = map! { "nom": "C:\\Été\\\"x\"\n", "n": 3.5, "oui": true, "rien": Json::Null, "liste": vec![1, 2] };
        assert_eq!(Json::parse(&value.to_string()), Some(value));
    }

    #[test]
    fn broken_or_hostile_text_is_refused() {
        for text in ["", "{", "[1,]", "{\"a\" 1}", "\"\u{1}\"", "1 2", "\"\\ud800\"", "\"\\ud800\\u0000\"", "nul", "\"\\u12"] {
            assert_eq!(Json::parse(text), None, "{text}");
        }
        assert_eq!(Json::parse(&"[".repeat(100_000)), None);
        assert_eq!(Json::parse(r#""\ud83d\ude00""#), Some("😀".into()));
    }
}
