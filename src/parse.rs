//! Parser for flat `key = value` configuration layers.

use std::collections::BTreeMap;
use std::fmt;

/// A parsed configuration file. Later assignments of the same key win.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Layer {
    entries: BTreeMap<String, String>,
}

impl Layer {
    /// Create an empty layer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a single key.
    pub fn insert(&mut self, key: String, value: String) {
        self.entries.insert(key, value);
    }

    /// Look up one key without disturbing the rest of the layer.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Iterate keys in sorted order so output stays stable.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Number of keys held by the layer.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the layer holds no keys.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Position and reason for a rejected line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parse a whole document, skipping blank lines and `#` comments.
pub fn parse_document(text: &str) -> Result<Layer, ParseError> {
    let mut layer = Layer::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = split_pair(line) else {
            return Err(ParseError {
                line: number,
                message: String::from("expected `key = value`"),
            });
        };
        let key = key.trim();
        if !valid_key(key) {
            return Err(ParseError {
                line: number,
                message: format!("invalid key `{key}`"),
            });
        }
        layer.insert(key.to_string(), normalize_value(value));
    }
    Ok(layer)
}

fn strip_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    for (offset, ch) in line.char_indices() {
        match quote {
            Some(open) if ch == open => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == '#' => return &line[..offset],
            None => {}
        }
    }
    line
}

fn split_pair(line: &str) -> Option<(&str, &str)> {
    let at = line.find('=')?;
    Some((&line[..at], &line[at + 1..]))
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn normalize_value(raw: &str) -> String {
    let value = raw.trim();
    let bytes = value.as_bytes();
    if bytes.len() >= 2 {
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            return value[1..value.len() - 1].to_string();
        }
    }
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pairs_and_ignores_comments() {
        let layer = parse_document("# base\nlog.level = info\nworker_count=4\n").unwrap();
        assert_eq!(layer.get("log.level"), Some("info"));
        assert_eq!(layer.get("worker_count"), Some("4"));
        assert_eq!(layer.len(), 2);
    }

    #[test]
    fn keeps_hash_inside_quotes() {
        let layer = parse_document("format = \"text # keep\"\n").unwrap();
        assert_eq!(layer.get("format"), Some("text # keep"));
    }

    #[test]
    fn rejects_lines_without_separator() {
        let err = parse_document("just-a-word\n").unwrap_err();
        assert_eq!(err.line, 1);
    }
}
