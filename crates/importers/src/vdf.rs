//! Parser for Valve's text KeyValues format (`.vdf`, `.acf`).
//!
//! Keys are matched without case, as Steam does: the same file can spell a
//! key `apps` or `Apps` depending on the client version.

use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    String(String),
    Object(Vec<(String, Value)>),
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum VdfError {
    #[error("unexpected end of file")]
    UnexpectedEnd,
    #[error("unexpected character `{0}` on line {1}")]
    UnexpectedCharacter(char, usize),
}

impl Value {
    /// The child at `key`, compared without case.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(entry_key, _)| entry_key.eq_ignore_ascii_case(key))
                .map(|(_, value)| value),
            Self::String(_) => None,
        }
    }

    /// Follows a path of keys, for example `["UserLocalConfigStore", "Software"]`.
    pub fn get_path(&self, path: &[&str]) -> Option<&Value> {
        path.iter().try_fold(self, |value, key| value.get(key))
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            Self::Object(_) => None,
        }
    }

    pub fn str_at(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Value::as_str)
    }

    pub fn u64_at(&self, key: &str) -> Option<u64> {
        self.str_at(key).and_then(|text| text.trim().parse().ok())
    }

    pub fn entries(&self) -> &[(String, Value)] {
        match self {
            Self::Object(entries) => entries,
            Self::String(_) => &[],
        }
    }
}

/// Parses a document. Returns the root object, which holds the top-level key
/// (for example `"libraryfolders"`).
pub fn parse(text: &str) -> Result<Value, VdfError> {
    let mut parser = Parser {
        chars: text.chars().peekable(),
        line: 1,
    };
    let entries = parser.parse_entries(false)?;
    Ok(Value::Object(entries))
}

struct Parser<'a> {
    chars: Peekable<Chars<'a>>,
    line: usize,
}

impl Parser<'_> {
    fn parse_entries(&mut self, is_nested: bool) -> Result<Vec<(String, Value)>, VdfError> {
        let mut entries = Vec::new();
        loop {
            self.skip_whitespace_and_comments();
            match self.chars.peek().copied() {
                None if is_nested => return Err(VdfError::UnexpectedEnd),
                None => return Ok(entries),
                Some('}') if is_nested => {
                    self.chars.next();
                    return Ok(entries);
                }
                Some(_) => {
                    let key = self.parse_token()?;
                    self.skip_whitespace_and_comments();
                    let value = match self.chars.peek().copied() {
                        Some('{') => {
                            self.chars.next();
                            Value::Object(self.parse_entries(true)?)
                        }
                        Some(_) => Value::String(self.parse_token()?),
                        None => return Err(VdfError::UnexpectedEnd),
                    };
                    self.skip_conditional();
                    entries.push((key, value));
                }
            }
        }
    }

    fn parse_token(&mut self) -> Result<String, VdfError> {
        match self.chars.peek().copied() {
            Some('"') => {
                self.chars.next();
                self.parse_quoted()
            }
            Some(character @ ('{' | '}')) => {
                Err(VdfError::UnexpectedCharacter(character, self.line))
            }
            Some(_) => Ok(self.parse_bare()),
            None => Err(VdfError::UnexpectedEnd),
        }
    }

    fn parse_quoted(&mut self) -> Result<String, VdfError> {
        let mut text = String::new();
        loop {
            match self.chars.next() {
                None => return Err(VdfError::UnexpectedEnd),
                Some('"') => return Ok(text),
                Some('\\') => match self.chars.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some(escaped @ ('\\' | '"')) => text.push(escaped),
                    // Steam writes Windows paths with doubled backslashes but
                    // older files contain lone ones: keep them as they are.
                    Some(other) => {
                        text.push('\\');
                        text.push(other);
                    }
                    None => return Err(VdfError::UnexpectedEnd),
                },
                Some(character) => {
                    if character == '\n' {
                        self.line += 1;
                    }
                    text.push(character);
                }
            }
        }
    }

    fn parse_bare(&mut self) -> String {
        let mut text = String::new();
        while let Some(&character) = self.chars.peek() {
            if character.is_whitespace() || matches!(character, '"' | '{' | '}') {
                break;
            }
            text.push(character);
            self.chars.next();
        }
        text
    }

    /// Skips a platform conditional such as `[$WIN32]` after a value.
    fn skip_conditional(&mut self) {
        while let Some(&character) = self.chars.peek() {
            if character == ' ' || character == '\t' {
                self.chars.next();
                continue;
            }
            if character == '[' {
                for skipped in self.chars.by_ref() {
                    if skipped == ']' {
                        break;
                    }
                }
            }
            break;
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.chars.peek().copied() {
                Some('\n') => {
                    self.line += 1;
                    self.chars.next();
                }
                Some(character) if character.is_whitespace() || character == '\u{feff}' => {
                    self.chars.next();
                }
                Some('/') => {
                    let mut lookahead = self.chars.clone();
                    lookahead.next();
                    if lookahead.peek() != Some(&'/') {
                        return;
                    }
                    for skipped in self.chars.by_ref() {
                        if skipped == '\n' {
                            self.line += 1;
                            break;
                        }
                    }
                }
                _ => return,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_objects() {
        let document = parse(
            r#"
            "AppState"
            {
                "appid"     "620"
                "name"      "Portal 2"
                "UserConfig" { "language" "english" }
            }
            "#,
        )
        .expect("valid document");

        let app = document.get("appstate").expect("root key, any case");
        assert_eq!(app.str_at("APPID"), Some("620"));
        assert_eq!(app.u64_at("appid"), Some(620));
        assert_eq!(
            app.get_path(&["userconfig", "language"])
                .and_then(Value::as_str),
            Some("english")
        );
    }

    #[test]
    fn handles_escapes_comments_and_conditionals() {
        let document = parse(
            "// a comment\n\"root\"\n{\n  \"path\" \"C:\\\\Program Files (x86)\\\\Steam\"\n  \"quote\" \"say \\\"hi\\\"\" [$WIN32]\n  bare value\n}\n",
        )
        .expect("valid document");
        let root = document.get("root").expect("root");
        assert_eq!(root.str_at("path"), Some("C:\\Program Files (x86)\\Steam"));
        assert_eq!(root.str_at("quote"), Some("say \"hi\""));
        assert_eq!(root.str_at("bare"), Some("value"));
    }

    #[test]
    fn reports_truncated_files() {
        assert_eq!(
            parse("\"root\" { \"a\" \"b\""),
            Err(VdfError::UnexpectedEnd)
        );
        assert_eq!(parse("\"root\" { \"a\" \"b"), Err(VdfError::UnexpectedEnd));
    }

    #[test]
    fn rejects_a_stray_brace() {
        assert!(matches!(
            parse("\"root\" { } }"),
            Err(VdfError::UnexpectedCharacter('}', 1))
        ));
    }

    #[test]
    fn tolerates_a_byte_order_mark() {
        let document = parse("\u{feff}\"root\" { \"a\" \"1\" }").expect("valid");
        assert_eq!(
            document.get("root").and_then(|root| root.str_at("a")),
            Some("1")
        );
    }
}
