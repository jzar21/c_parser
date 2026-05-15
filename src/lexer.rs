use crate::tokens::{Position, Span, Token, TokenKind};
use std::fmt;

const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

#[allow(dead_code)]
#[derive(Debug)]
pub enum LexErrorKind {
    UnexpectedCharacter,
    UnterminatedString,
    InvalidNumber,
    InvalidEscapeSequence,
    UnterminatedComment,
}

pub struct LexError {
    kind: LexErrorKind,
    span: Span,
    message: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{:?}: {} at {}{}",
            RED,
            self.kind,
            self.message,
            self.span.start(),
            RESET,
        )
    }
}

pub struct TokenResult(pub Result<Token, LexError>);

impl fmt::Display for TokenResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Ok(token) => write!(f, "{}", token),
            Err(err) => write!(f, "{}", err),
        }
    }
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
            line: 1,
            column: 1,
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
            self.column = 1;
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
            Some(c) => c.is_whitespace(),
            None => false,
        }
    }

    pub fn is_eof(&self) -> bool {
        self.current >= self.input.len()
    }

    pub fn next_token(&mut self) -> Result<Token, LexError> {
        self.skip_whitespace();

        let line = self.line;
        let column = self.column;
        let offset = self.current;
        let start_pos = Position::new(line, column, offset);
        let end_pos = start_pos.clone();
        let span = Span::new(&start_pos, &end_pos);

        if self.is_eof() {
            return Ok(Token::new(TokenKind::EOF, &"".to_string(), &span));
        }

        match self.advance() {
            Some('+') => Ok(Token::new(TokenKind::Plus, &"+".to_string(), &span)),
            Some('-') => Ok(Token::new(TokenKind::Minus, &"-".to_string(), &span)),
            Some('*') => self.handle_star(),
            Some('=') => Ok(Token::new(TokenKind::Equal, &"=".to_string(), &span)),
            Some('(') => Ok(Token::new(TokenKind::LParen, &"(".to_string(), &span)),
            Some(')') => Ok(Token::new(TokenKind::RParen, &")".to_string(), &span)),
            Some('{') => Ok(Token::new(TokenKind::LBrace, &"{".to_string(), &span)),
            Some('}') => Ok(Token::new(TokenKind::RBrace, &"}".to_string(), &span)),
            Some(';') => Ok(Token::new(TokenKind::Semicolon, &";".to_string(), &span)),
            Some(',') => Ok(Token::new(TokenKind::Comma, &",".to_string(), &span)),
            Some('\'') => Ok(Token::new(TokenKind::Quote, &"'".to_string(), &span)),
            Some('\"') => Ok(Token::new(TokenKind::DoubleQuote, &"\"".to_string(), &span)),
            Some('.') => Ok(Token::new(TokenKind::Dot, &".".to_string(), &span)),
            Some('\\') => Ok(Token::new(TokenKind::BackSlash, &"\\".to_string(), &span)),
            Some('/') => self.handle_slash(),
            Some(c) if c.is_ascii_alphabetic() || c == '_' => self.read_identifier(c),
            Some(c) if c.is_ascii_digit() => self.read_number(c),
            Some(c) => Err(LexError {
                kind: LexErrorKind::UnexpectedCharacter,
                span: span,
                message: format!("Unexpected character '{}'", c),
            }),
            None => Ok(Token::new(TokenKind::EOF, &"".to_string(), &span)),
        }
    }

    fn handle_star(&mut self) -> Result<Token, LexError> {
        let start = self.position();
        let mut lexeme = String::from("*");

        let kind = if self.peek_char() == Some('/') {
            lexeme.push(self.advance().unwrap());
            TokenKind::EndMultiLineComment
        } else {
            TokenKind::Star
        };

        Ok(self.make_token(kind, lexeme, start))
    }

    fn handle_slash(&mut self) -> Result<Token, LexError> {
        let start = self.position();
        let mut lexeme = String::from("/");

        let kind = match self.peek_char() {
            Some('/') => {
                lexeme.push(self.advance().unwrap());
                TokenKind::LineComment
            }
            Some('*') => {
                lexeme.push(self.advance().unwrap());
                TokenKind::BeginMultiLineComment
            }
            _ => TokenKind::Slash,
        };

        Ok(self.make_token(kind, lexeme, start))
    }

    fn read_identifier(&mut self, start_c: char) -> Result<Token, LexError> {
        let start = self.position();
        let mut lexeme = String::new();
        lexeme.push(start_c);

        while matches!(self.peek_char(), Some(c) if c.is_ascii_alphanumeric() || c == '_') {
            lexeme.push(self.advance().unwrap());
        }

        Ok(self.make_token(Lexer::token_keyword(&lexeme), lexeme, start))
    }

    fn read_number(&mut self, start_c: char) -> Result<Token, LexError> {
        let start = self.position();
        let mut lexeme = String::new();
        lexeme.push(start_c);

        while let Some(c) = self.peek_char() {
            if c.is_ascii_digit() {
                lexeme.push(self.advance().unwrap());
            } else if c.is_ascii_alphabetic() {
                return Err(LexError {
                    kind: LexErrorKind::UnexpectedCharacter,
                    span: Span::new(&start, &self.position()),
                    message: format!("Identifiers must not begin with numbers"),
                });
            } else {
                break;
            }
        }

        Ok(self.make_token(TokenKind::IntegerLiteral, lexeme, start))
    }

    fn token_keyword(lexeme: &str) -> TokenKind {
        match lexeme {
            "int" => TokenKind::Int,
            "char" => TokenKind::Char,
            "return" => TokenKind::Return,
            "while" => TokenKind::While,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "void" => TokenKind::Void,
            _ => TokenKind::Identifier,
        }
    }

    fn position(&self) -> Position {
        Position::new(self.line, self.column, self.current)
    }

    fn make_token(&self, kind: TokenKind, lexeme: String, start: Position) -> Token {
        let end = self.position();
        Token::new(kind, &lexeme, &Span::new(&start, &end))
    }
}
