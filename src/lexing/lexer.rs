use crate::lexing::Token;
use miette::{Diagnostic, NamedSource, SourceSpan};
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
    #[error("failed number parse")]
    #[diagnostic(code(lexer::failed_number_parse))]
    FailedNumberParse {
        #[label("invalid digits did not parse")]
        span: SourceSpan,
    },
}

/// Lexer structure
pub struct Lexer<'a> {
    /// raw string to source file path (used as a named path for errors)
    filepath: Arc<str>,
    /// raw string with source code
    source: &'a str,
    /// last token's ending byte position (start of new token lex)
    pos: usize,
    /// current byte offset from `pos` in the lex
    offset: usize,
    /// current line position in the lex
    line: usize,
}

impl<'a> Lexer<'a> {
    /// creates a lexer from the given source string
    ///
    /// # Arguments
    ///
    /// * `filepath` - string to source file path (used as a named path for errors)
    /// * `source` - raw string slice with source code
    pub fn new(filepath: impl Into<Arc<str>>, source: &'a str) -> Self {
        Self {
            filepath: filepath.into(),
            source,
            pos: 0,
            offset: 0,
            line: 0,
        }
    }

    /// scans tokens from source string lexer was built with, returning
    /// either a vector of tokens or a lexer error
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

    /// scans next token from source string given current state
    fn scan_next_token(&mut self) -> Result<Token, miette::Report> {
        // consume all whitespace characters
        self.skip_whitespace();

        // get next character
        let c = self.consume();

        // match for token
        let result = match c {
            Some('(') => Ok(Token::LeftParen),
            Some(')') => Ok(Token::RightParen),
            Some('{') => Ok(Token::LeftBrace),
            Some('}') => Ok(Token::RightBrace),
            Some(',') => Ok(Token::Comma),
            Some('.') => Ok(Token::Dot),
            Some('-') => Ok(Token::Minus),
            Some('+') => Ok(Token::Plus),
            Some(';') => Ok(Token::Semicolon),
            Some('*') => Ok(Token::Star),
            Some('!') => Ok(self.if_next_matches('=', Token::BangEqual, Token::Bang)),
            Some('=') => Ok(self.if_next_matches('=', Token::EqualEqual, Token::Equal)),
            Some('<') => Ok(self.if_next_matches('=', Token::LessEqual, Token::Less)),
            Some('>') => Ok(self.if_next_matches('=', Token::GreaterEqual, Token::Greater)),
            Some('/') => {
                if self.peek() == Some('/') {
                    self.skip_until_newline();
                    self.pos += self.offset;
                    self.offset = 0;
                    // hacky and recursive, might fix later but could
                    // cause stack problems if large file
                    return self.scan_next_token();
                } else {
                    Ok(Token::Slash)
                }
            }
            Some('"') => self.lex_literal_string(),
            Some('0'..='9') => self.lex_literal_number(),
            Some(c) => {
                if c.is_alphabetic() || c == '_' {
                    Ok(self.lex_identifier())
                } else {
                    Err(LexerError::UnexpectedCharacter {
                        c,
                        span: (self.pos, self.offset).into(),
                    })
                }
            }
            None => return Ok(Token::EOF),
        };

        self.pos += self.offset;
        self.offset = 0;

        result.map_err(|error| {
            miette::Report::new(error).with_source_code(NamedSource::new(
                self.filepath.as_ref(),
                self.source.to_string(),
            ))
        })
    }

    /// chooses matched or unmatched based on the result of the next character in the source string
    ///
    /// # Arguments
    ///
    /// * `expected` - character expected next in source string
    /// * `matched` - token returned if expected is matched
    /// * `unmatched` - token returned if expected is not matched
    fn if_next_matches(&mut self, expected: char, matched: Token, unmatched: Token) -> Token {
        if self.peek() == Some(expected) {
            self.consume();
            matched
        } else {
            unmatched
        }
    }

    /// advances lexer one character, returning either the character, or None if EOF
    fn consume(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.offset += c.len_utf8();
        Some(c)
    }

    /// returns next character if not EOF, without advancing the lexer
    fn peek(&mut self) -> Option<char> {
        self.source[(self.pos + self.offset)..].chars().next()
    }

    /// returns `n`th next character if not EOF, without advancing the lexer
    fn peek_nth(&mut self, n: usize) -> Option<char> {
        self.source[(self.pos + self.offset)..].chars().nth(n)
    }

    /// advances the lexer forward, discarding all characters until a newline is met
    fn skip_until_newline(&mut self) {
        loop {
            match self.peek() {
                None | Some('\n') => break,
                Some(_) => {
                    // safe to unwrap here without panic, since we just peeked
                    self.consume().unwrap();
                }
            }
        }
    }

    /// advances lexer forward until a keyword or identifier token type can be tokenized and returned
    fn lex_identifier(&mut self) -> Token {
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                self.consume();
            } else {
                break;
            }
        }
        let literal = &self.source[self.pos..(self.pos + self.offset)];
        Token::keyword_or_identifier(literal)
    }

    /// advances lexer forward until a number literal can be tokenized and returned
    /// *note*: a lexer error can occur if the parsed value cannot be interpretted as a f64, in this
    /// case the error returned is a `LexerError::FailedNumberParse`
    fn lex_literal_number(&mut self) -> Result<Token, LexerError> {
        // collect as many digits as we can
        while matches!(self.peek(), Some('0'..='9')) {
            self.consume();
        }

        // count decimal if there is a dot in the middle
        if self.peek() == Some('.') && matches!(self.peek_nth(1), Some('0'..='9')) {
            self.consume();
            while matches!(self.peek(), Some('0'..='9')) {
                self.consume();
            }
        }

        let literal = &self.source[self.pos..(self.pos + self.offset)];
        match literal.parse::<f64>() {
            Ok(n) => Ok(Token::Number(n)),
            Err(_) => Err(LexerError::FailedNumberParse {
                span: (self.pos, self.offset).into(),
            }),
        }
    }

    /// advances the lexer until a string literal can be tokenized and returned
    fn lex_literal_string(&mut self) -> Result<Token, LexerError> {
        let mut literal = String::new();
        loop {
            match self.consume() {
                Some('"') => return Ok(Token::String(literal)),
                Some('\n') => {
                    self.line += 1;
                    literal.push('\n');
                }
                Some(c) => literal.push(c),
                None => {
                    return Err(LexerError::UnterminatedString {
                        span: (self.pos, self.offset).into(),
                    });
                }
            }
        }
    }

    /// advances the lexer forward, discarding until non-whitespace is hit
    fn skip_whitespace(&mut self) {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\r') => {
                    self.consume();
                }
                Some('\n') => {
                    self.consume();
                    self.line += 1;
                }
                _ => break,
            };
        }
        // reset new lex position
        self.pos += self.offset;
        self.offset = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_char_tokens() {
        let mut lexer = Lexer::new("single_chars", "(){},.-+;/*");
        let token_parse = lexer.scan_tokens().unwrap();
        let token_expected = vec![
            Token::LeftParen,
            Token::RightParen,
            Token::LeftBrace,
            Token::RightBrace,
            Token::Comma,
            Token::Dot,
            Token::Minus,
            Token::Plus,
            Token::Semicolon,
            Token::Slash,
            Token::Star,
        ];
        assert_eq!(token_parse, token_expected);
    }

    #[test]
    fn double_char_tokens() {
        let mut lexer = Lexer::new("double_chars", "! < > = != <= >= ==");
        let token_parse = lexer.scan_tokens().unwrap();
        let token_expected = vec![
            Token::Bang,
            Token::Less,
            Token::Greater,
            Token::Equal,
            Token::BangEqual,
            Token::LessEqual,
            Token::GreaterEqual,
            Token::EqualEqual,
        ];
        assert_eq!(token_parse, token_expected);
    }

    #[test]
    fn comment_skip() {
        let mut lexer = Lexer::new("comment_skip", "{// this is a comment\n}");
        let token_parse = lexer.scan_tokens().unwrap();
        let token_expected = vec![Token::LeftBrace, Token::RightBrace];
        assert_eq!(token_parse, token_expected);
    }

    #[test]
    fn string_literal() {
        let mut lexer = Lexer::new("string_literal", "{\"hello\"}");
        let token_parse = lexer.scan_tokens().unwrap();
        let token_expected = vec![
            Token::LeftBrace,
            Token::String("hello".to_string()),
            Token::RightBrace,
        ];
        assert_eq!(token_parse, token_expected);
    }

    #[test]
    fn number_literal() {
        {
            // test decimal
            let mut lexer = Lexer::new("number_literal", "3.1415");
            let token_parse = lexer.scan_tokens().unwrap();
            let token_expected = vec![Token::Number(3.1415)];
            assert_eq!(token_parse, token_expected);
        }
        {
            // test integer with end dot
            let mut lexer = Lexer::new("number_literal", "31415.");
            let token_parse = lexer.scan_tokens().unwrap();
            let token_expected = vec![Token::Number(31415.0), Token::Dot];
            assert_eq!(token_parse, token_expected);
        }
        {
            // test integer with start dot
            let mut lexer = Lexer::new("number_literal", ".31415");
            let token_parse = lexer.scan_tokens().unwrap();
            let token_expected = vec![Token::Dot, Token::Number(31415.0)];
            assert_eq!(token_parse, token_expected);
        }
    }

    #[test]
    fn identifier() {
        {
            // normal identifier
            let mut lexer = Lexer::new("identifier", "id_entifier");
            let token_parse = lexer.scan_tokens().unwrap();
            let token_expected = vec![Token::Identifier("id_entifier".to_string())];
            assert_eq!(token_parse, token_expected);
        }
        {
            // number then identifier
            let mut lexer = Lexer::new("identifier", "123id_");
            let token_parse = lexer.scan_tokens().unwrap();
            let token_expected = vec![Token::Number(123.0), Token::Identifier("id_".to_string())];
            assert_eq!(token_parse, token_expected);
        }
    }

    #[test]
    fn keywords() {
        {
            // normal identifier
            let mut lexer = Lexer::new(
                "keywords",
                "and class else false fn for if null or print return super this true var while andwhile",
            );
            let token_parse = lexer.scan_tokens().unwrap();
            let token_expected = vec![
                Token::And,
                Token::Class,
                Token::Else,
                Token::False,
                Token::Function,
                Token::For,
                Token::If,
                Token::Null,
                Token::Or,
                Token::Print,
                Token::Return,
                Token::Super,
                Token::This,
                Token::True,
                Token::Var,
                Token::While,
                Token::Identifier("andwhile".to_string()),
            ];
            assert_eq!(token_parse, token_expected);
        }
    }

    #[test]
    fn unterminated_literal() {
        let mut lexer = Lexer::new("unexpected_character", "{\"hello}");
        assert!(lexer.scan_tokens().is_err());
    }

    #[test]
    fn unexpected_character() {
        let mut lexer = Lexer::new("unexpected_character", "@");
        assert!(lexer.scan_tokens().is_err());
    }
}
