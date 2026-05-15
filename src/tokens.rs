use core::fmt;

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum TokenKind {
    // keywords
    If,
    Else,
    While,
    Return,
    Int,
    Char,
    Void,

    // identificadores y literales
    Identifier,
    IntegerLiteral,
    FloatLiteral,
    StringLiteral,
    CharLiteral,

    // operadores
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    EqualEqual,
    BangEqual,
    Quote,
    DoubleQuote,
    Dot,
    BackSlash,

    // delimitadores
    LParen,
    RParen,
    LBrace,
    RBrace,
    Semicolon,
    Comma,
    LineComment,
    BeginMultiLineComment,
    EndMultiLineComment,

    EOF,
}

#[derive(Clone, Debug)]
pub struct Position {
    line: usize,
    column: usize,
    offset: usize,
}

impl Position {
    pub fn new(line: usize, column: usize, offset: usize) -> Self {
        Self {
            line: line,
            column: column,
            offset: offset,
        }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line: {} column: {} offset: {}",
            self.line, self.column, self.offset
        )
    }
}

#[derive(Clone)]
pub struct Span {
    start: Position,
    end: Position,
}

impl Span {
    pub fn new(start: &Position, end: &Position) -> Self {
        Self {
            start: start.clone(),
            end: end.clone(),
        }
    }

    pub fn start(&self) -> &Position {
        &self.start
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "start: {}; end: {}", self.start, self.end)
    }
}

pub struct Token {
    kind: TokenKind,
    lexeme: String,
    span: Span,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Token: {:?}, Lexeme: '{}', Span: {}",
            self.kind, self.lexeme, self.span
        )
    }
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: &String, span: &Span) -> Self {
        Self {
            kind: kind,
            lexeme: lexeme.to_string(),
            span: span.clone(),
        }
    }
}
