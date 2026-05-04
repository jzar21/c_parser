use crate::tokens::{Position, Span, Token, TokenKind};

enum LexErrorKind {
    UnexpectedCharacter,
    UnterminatedString,
    InvalidNumber,
    InvalidEscapeSequence,
    UnterminatedComment,
}

struct LexError {
    kind: LexErrorKind,
    span: Span,
    message: String,
}

#[derive(Debug)]
pub struct Lexer {
    input: Vec<char>,
    current: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(path: &String) -> std::io::Result<Self> {
        let input = std::fs::read_to_string(path)?.chars().collect();

        Ok(Self {
            input,
            current: 0,
            line: 0,
            column: 0,
        })
    }

    fn peek_char(&self) -> Option<char> {
        if self.current >= self.input.len() {
            return None;
        }

        Some(self.input[self.current])
    }

    pub fn advance(&mut self) -> Option<char> {
        let c = self.peek_char()?;
        self.current += 1;
        self.column += 1;

        if c == '\n' || c == '\r' {
            self.column = 0;
            self.line += 1;
        }

        Some(c)
    }

    fn skip_whitespace(&mut self) {
        while self.is_whithespace() {
            self.advance();
        }
    }

    fn is_whithespace(&self) -> bool {
        match self.peek_char() {
            Some(c) => c == ' ' || c == '\n' || c == '\t' || c == '\r',
            None => false,
        }
    }

    fn is_eof(&self) -> bool {
        self.current >= self.input.len()
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        if self.is_eof() {
            return Token {
                kind: TokenKind::EOF,
                lexeme: "".to_string(),
                span: Span {
                    start: Position {
                        line: self.line,
                        column: self.column,
                        offset: self.current,
                    },
                    end: Position {
                        line: self.line,
                        column: self.column,
                        offset: self.current,
                    },
                },
            };
        }

        let start_pos = Position {
            line: self.line,
            column: self.column,
            offset: self.current,
        };

        let end_pos = start_pos.clone();

        match self.advance() {
            Some('+') => Token {
                kind: TokenKind::Plus,
                lexeme: "+".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some('-') => Token {
                kind: TokenKind::Minus,
                lexeme: "-".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some('*') => Token {
                kind: TokenKind::Star,
                lexeme: "*".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some('=') => Token {
                kind: TokenKind::Equal,
                lexeme: "=".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some('(') => Token {
                kind: TokenKind::LParen,
                lexeme: "(".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some(')') => Token {
                kind: TokenKind::RParen,
                lexeme: ")".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some('{') => Token {
                kind: TokenKind::LBrace,
                lexeme: "{".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some('}') => Token {
                kind: TokenKind::RBrace,
                lexeme: "}".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some(';') => Token {
                kind: TokenKind::Semicolon,
                lexeme: ";".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some(',') => Token {
                kind: TokenKind::Comma,
                lexeme: ",".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
            Some(c) if c.is_ascii_alphabetic() || c == '_' => self.read_identifier(c),
            Some(c) if c.is_ascii_digit() => self.read_number(),
            Some(c) => panic!("Unexpected character: {}", c),
            None => Token {
                kind: TokenKind::EOF,
                lexeme: "".to_string(),
                span: Span {
                    start: start_pos,
                    end: end_pos,
                },
            },
        }
    }

    fn read_identifier(&mut self, start_c: char) -> Token {
        let start = Position {
            line: self.line,
            column: self.column,
            offset: self.current,
        };

        let mut lexeme = String::new();
        lexeme.push(start_c);

        while let Some(c) = self.peek_char() {
            if c.is_ascii_alphanumeric() || c == '_' {
                lexeme.push(self.advance().unwrap());
            } else {
                break;
            }
        }

        let end = Position {
            line: self.line,
            column: self.column,
            offset: self.current,
        };

        Token {
            kind: TokenKind::Identifier,
            lexeme,
            span: Span { start, end },
        }
    }

    fn read_number(&self) -> Token {
        todo!()
    }
}
