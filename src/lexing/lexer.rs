use crate::lexing::Token;
use miette::{Diagnostic, NamedSource, SourceSpan};
use std::iter::Peekable;
use std::str::Chars;
use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Debug, Diagnostic)]
pub enum LexerError {
    #[error("unexpected character '{c}'")]
    #[diagnostic(code(lexer::unexpected_char))]
    UnexpectedCharacter {
        c: char,
        #[label("this character")]
        span: SourceSpan,
    },

    #[error("unterminated string literal")]
    #[diagnostic(
        code(lexer::unterminated_string),
        help("did you forget a closing `\"`?")
    )]
    UnterminatedString {
        #[label("string starts here")]
        span: SourceSpan,
    },
}

pub struct Lexer<'a> {
    filepath: Arc<str>,
    source: &'a str,
    chars: Peekable<Chars<'a>>,
    byte_pos: usize,
    line_pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(filepath: impl Into<Arc<str>>, source: &'a str) -> Self {
        return Self {
            filepath: filepath.into(),
            source,
            chars: source.chars().peekable(),
            byte_pos: 0,
            line_pos: 0,
        };
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, miette::Report> {
        let mut tokens = Vec::new();
        loop {
            let token = self.scan_next_token();
            match token {
                Ok(t) => match t {
                    Token::EOF => break,
                    _ => tokens.push(t),
                },
                Err(e) => return Err(e),
            }
        }
        Ok(tokens)
    }

    fn scan_next_token(&mut self) -> Result<Token, miette::Report> {
        let previous_byte_pos = self.byte_pos;
        let c = self.consume_next_character();
        let error = match c {
            Some('(') => return Ok(Token::LeftParen),
            Some(')') => return Ok(Token::RightParen),
            Some('{') => return Ok(Token::LeftBrace),
            Some('}') => return Ok(Token::RightBrace),
            Some(',') => return Ok(Token::Comma),
            Some('.') => return Ok(Token::Dot),
            Some('-') => return Ok(Token::Minus),
            Some('+') => return Ok(Token::Plus),
            Some(';') => return Ok(Token::Semicolon),
            Some('/') => return Ok(Token::Slash),
            Some('*') => return Ok(Token::Star),
            Some('!') => return Ok(self.match_double('=', Token::BangEqual, Token::Bang)),
            Some('=') => return Ok(self.match_double('=', Token::EqualEqual, Token::Equal)),
            Some('<') => return Ok(self.match_double('=', Token::LessEqual, Token::Less)),
            Some('>') => return Ok(self.match_double('=', Token::GreaterEqual, Token::Greater)),
            Some(c) => LexerError::UnexpectedCharacter {
                c,
                span: (previous_byte_pos, self.byte_pos - previous_byte_pos).into(),
            },
            None => return Ok(Token::EOF),
        };

        Err(
            miette::Report::new(error).with_source_code(NamedSource::new(
                self.filepath.as_ref(),
                self.source.to_string(),
            )),
        )
    }

    fn match_double(&mut self, expected: char, matched: Token, unmatched: Token) -> Token {
        if self.peek_next_character() == Some(&expected) {
            self.consume_next_character();
            matched
        } else {
            unmatched
        }
    }

    fn consume_next_character(&mut self) -> Option<char> {
        loop {
            let c = self.chars.next()?;
            self.byte_pos += c.len_utf8();
            match c {
                '\n' => self.line_pos += 1,
                ' ' => (),
                _ => return Some(c),
            }
        }
    }

    fn peek_next_character(&mut self) -> Option<&char> {
        return self.chars.peek();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values() {
        let mut l = Lexer::new("test", "{}");
        let next_token = l.scan_tokens().unwrap();
        assert_eq!(next_token[0], Token::LeftBrace);
    }
}
