// A JSON parser that follows RFC 8259.

use crate::error::{Error, Result};

pub enum Value {
    // Nothing in the settings is one of these.
    Other,
    // As it's written, because only 64 is an integer, not 64.0.
    Number(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, name: &str) -> Option<&Value> {
        let Value::Object(members) = self else {
            return None;
        };
        members
            .iter()
            .rev()
            .find(|(member, _)| member == name)
            .map(|(_, value)| value)
    }

    pub fn as_f64(&self) -> Option<f64> {
        let Value::Number(text) = self else {
            return None;
        };
        text.parse().ok()
    }

    pub fn as_u32(&self) -> Option<u32> {
        let Value::Number(text) = self else {
            return None;
        };
        text.parse().ok()
    }
}

pub fn parse(text: &str) -> Result<Value> {
    let mut parser = Parser {
        text,
        position: 0,
        depth: 0,
    };
    let value = parser.value()?;
    parser.skip_whitespace();
    if parser.position < text.len() {
        return Err(parser.error("expected the end of the file"));
    }
    Ok(value)
}

// The parser recurses for each level, so a file nested much deeper would overflow the stack.
const MAX_DEPTH: usize = 128;

struct Parser<'a> {
    text: &'a str,
    // In bytes.
    position: usize,
    depth: usize,
}

impl Parser<'_> {
    fn error(&self, message: &str) -> Error {
        let before = &self.text[..self.position];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        Error::new(format!("line {line}, column {column}: {message}"))
    }

    fn peek(&self) -> Option<char> {
        self.text[self.position..].chars().next()
    }

    fn eat(&mut self, expected: char) -> bool {
        let found = self.peek() == Some(expected);
        if found {
            self.position += expected.len_utf8();
        }
        found
    }

    fn skip_whitespace(&mut self) {
        while let Some(' ' | '\t' | '\n' | '\r') = self.peek() {
            self.position += 1;
        }
    }

    fn value(&mut self) -> Result<Value> {
        self.skip_whitespace();
        match self.peek() {
            Some(bracket @ ('{' | '[')) => {
                if self.depth == MAX_DEPTH {
                    return Err(self.error("arrays and objects are nested too deeply"));
                }
                self.depth += 1;
                self.position += 1;
                let value = if bracket == '{' {
                    self.object()
                } else {
                    self.array()
                };
                self.depth -= 1;
                value
            }
            Some('"') => self.string().map(|_| Value::Other),
            Some('-' | '0'..='9') => self.number(),
            _ => {
                for word in ["true", "false", "null"] {
                    if self.text[self.position..].starts_with(word) {
                        self.position += word.len();
                        return Ok(Value::Other);
                    }
                }
                Err(self.error("expected a value"))
            }
        }
    }

    fn object(&mut self) -> Result<Value> {
        let mut members = Vec::new();
        self.skip_whitespace();
        if self.eat('}') {
            return Ok(Value::Object(members));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some('"') {
                return Err(self.error("expected a name in double quotes"));
            }
            let name = self.string()?;
            self.skip_whitespace();
            if !self.eat(':') {
                return Err(self.error("expected ':'"));
            }
            members.push((name, self.value()?));
            self.skip_whitespace();
            if self.eat('}') {
                return Ok(Value::Object(members));
            }
            if !self.eat(',') {
                return Err(self.error("expected ',' or '}'"));
            }
        }
    }

    fn array(&mut self) -> Result<Value> {
        let mut values = Vec::new();
        self.skip_whitespace();
        if self.eat(']') {
            return Ok(Value::Array(values));
        }
        loop {
            values.push(self.value()?);
            self.skip_whitespace();
            if self.eat(']') {
                return Ok(Value::Array(values));
            }
            if !self.eat(',') {
                return Err(self.error("expected ',' or ']'"));
            }
        }
    }

    fn string(&mut self) -> Result<String> {
        self.position += 1;
        let mut string = String::new();
        loop {
            let Some(character) = self.peek() else {
                return Err(self.error("expected '\"' to end the string"));
            };
            match character {
                '"' => {
                    self.position += 1;
                    return Ok(string);
                }
                '\\' => {
                    self.position += 1;
                    string.push(self.escape_sequence()?);
                }
                '\0'..='\u{1F}' => {
                    return Err(self.error("strings can't contain control characters"));
                }
                _ => {
                    self.position += character.len_utf8();
                    string.push(character);
                }
            }
        }
    }

    // After the backslash.
    fn escape_sequence(&mut self) -> Result<char> {
        let character = match self.peek() {
            Some(character @ ('"' | '\\' | '/')) => character,
            Some('b') => '\u{8}',
            Some('f') => '\u{C}',
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('u') => {
                self.position += 1;
                return self.unicode_escape();
            }
            _ => return Err(self.error("unknown escape sequence")),
        };
        self.position += 1;
        Ok(character)
    }

    // After "\u": UTF-16 in hexadecimal. Some characters take two, as in \uD83D\uDE97.
    fn unicode_escape(&mut self) -> Result<char> {
        let mut units = vec![self.hex_digits()?];
        if (0xD800..0xDC00).contains(&units[0]) && self.text[self.position..].starts_with("\\u") {
            self.position += 2;
            units.push(self.hex_digits()?);
        }
        match String::from_utf16(&units)
            .ok()
            .and_then(|text| text.chars().next())
        {
            Some(character) => Ok(character),
            None => Err(self.error("unpaired UTF-16 surrogate")),
        }
    }

    fn hex_digits(&mut self) -> Result<u16> {
        let digits = self
            .text
            .get(self.position..self.position + 4)
            .filter(|digits| digits.chars().all(|digit| digit.is_ascii_hexdigit()))
            .ok_or_else(|| self.error("expected four hex digits after \\u"))?;
        self.position += 4;
        Ok(u16::from_str_radix(digits, 16).unwrap())
    }

    fn number(&mut self) -> Result<Value> {
        let start = self.position;
        self.eat('-');
        let leading_zero = self.peek() == Some('0');
        let digits = self.digits();
        if digits == 0 || (leading_zero && digits > 1) {
            return Err(self.error("numbers start with one 0, or with another digit"));
        }
        if self.eat('.') && self.digits() == 0 {
            return Err(self.error("expected a digit after '.'"));
        }
        if self.eat('e') || self.eat('E') {
            let _ = self.eat('+') || self.eat('-');
            if self.digits() == 0 {
                return Err(self.error("expected a digit in the exponent"));
            }
        }
        Ok(Value::Number(self.text[start..self.position].to_string()))
    }

    // How many there were.
    fn digits(&mut self) -> usize {
        let start = self.position;
        while self
            .peek()
            .is_some_and(|character| character.is_ascii_digit())
        {
            self.position += 1;
        }
        self.position - start
    }
}
